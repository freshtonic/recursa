//! Generated `Plausible` implementations: sampling with a context.
//!
//! `Plausible` is `Arbitrary` with one more input, the context that `plausible(context = ...)` in
//! `grammar!` names. The generated sampler makes the same promise as the generated `Arbitrary`:
//! a value it samples has a rendering that parses back. It differs in four ways:
//!
//! - it samples again when a `#[validate(...)]` hook refuses the value, because it builds the type
//!   that the hook takes;
//! - it always avoids an `#[implausible]` variant, as `SampleMode::Plausible` does;
//! - `#[plausible(when = ...)]` removes a variant from the choice, and `#[plausible(with = ...)]`
//!   samples a field with the author's own function;
//! - an `arena_ast` grammar needs no seed mirror, because the context carries the arena
//!   (`InArena`), so the sampler builds the arena value directly.

use super::*;

#[derive(Clone, Debug, Default)]
/// The authored inputs of generated `Plausible` sampling.
pub(super) struct PlausiblePlan {
    /// The context type of `plausible(context = ...)`, or `None` to sample in every context.
    pub(super) context: Option<crate::source_syntax::PlausibleContext>,
    /// The `when` condition of each variant that declares one.
    conditions: BTreeMap<(NodeId, ResolvedVariantId), syn::Expr>,
    /// The `with` sampler of each field that declares one.
    samplers: BTreeMap<ResolvedFieldId, syn::Expr>,
    /// The content tokens whose author writes `Plausible` by hand.
    omitted_tokens: BTreeSet<ContentTokenId>,
}

impl PlausiblePlan {
    /// Renders the canonical form that the identity of a Generation includes, or nothing when the
    /// grammar declares no input of `Plausible` sampling.
    pub(super) fn canonical(&self) -> Option<String> {
        if self.context.is_none()
            && self.conditions.is_empty()
            && self.samplers.is_empty()
            && self.omitted_tokens.is_empty()
        {
            return None;
        }
        let context = self
            .context
            .as_ref()
            .map(|context| context.ty.to_token_stream().to_string());
        let conditions = self
            .conditions
            .iter()
            .map(|(owner, condition)| (owner, condition.to_token_stream().to_string()))
            .collect::<Vec<_>>();
        let samplers = self
            .samplers
            .iter()
            .map(|(field, sampler)| (field, sampler.to_token_stream().to_string()))
            .collect::<Vec<_>>();
        Some(format!(
            "{context:?}:{conditions:?}:{samplers:?}:{:?}",
            self.omitted_tokens
        ))
    }
}

/// Collects the authored inputs of `Plausible` sampling.
///
/// Source-model lowering reports a malformed `#[plausible(...)]`, so one that cannot be read here
/// declares nothing.
pub(super) fn plan_plausible(
    resolved: &ResolvedSourceGrammar,
    omitted_tokens: BTreeSet<ContentTokenId>,
) -> PlausiblePlan {
    let mut plan = PlausiblePlan {
        context: resolved.build_inputs.plausible_context.clone(),
        omitted_tokens,
        ..PlausiblePlan::default()
    };
    for node in &resolved.nodes {
        for field in &node.fields {
            if let Ok(Some(sampler)) = crate::source_syntax::plausible_sampler(&field.metas) {
                plan.samplers.insert(field.id, sampler);
            }
        }
        let ResolvedNodeBody::Enum { variants } = &node.body else {
            continue;
        };
        for variant in variants {
            if let Ok(Some(condition)) = crate::source_syntax::plausible_condition(&variant.metas) {
                plan.conditions.insert((node.id, variant.id), condition);
            }
        }
    }
    plan
}

/// The generic parameters and the context type that every generated sampler shares.
struct SamplerSignature {
    /// Lifetimes: the input bytes, those of the context, and the arena of a type with none.
    lifetimes: Vec<syn::GenericParam>,
    /// The context type parameter of a grammar that names no context.
    context_parameter: Option<syn::GenericParam>,
    /// The context type.
    context: Type,
}

impl SamplerSignature {
    /// Derives the signature of a sampler for a type with the given generics.
    fn new(plan: &EmissionPlan, generics: &syn::Generics) -> Self {
        let facade = &plan.facade;
        let module_anchor = &plan.module_anchor;
        let mut lifetimes: Vec<syn::GenericParam> = vec![syn::parse_quote!('__recursa_plausible)];
        let (context, context_parameter): (Type, Option<syn::GenericParam>) =
            match &plan.plausible.context {
                Some(context) => {
                    let named = (0..context.lifetimes)
                        .map(crate::source_syntax::plausible_context_lifetime)
                        .collect::<Vec<_>>();
                    lifetimes.extend(
                        named
                            .iter()
                            .map(|lifetime| -> syn::GenericParam { syn::parse_quote!(#lifetime) }),
                    );
                    let ty = if named.is_empty() {
                        syn::parse_quote!(#module_anchor::__RecursaPlausibleContext)
                    } else {
                        syn::parse_quote!(#module_anchor::__RecursaPlausibleContext<#(#named),*>)
                    };
                    (ty, None)
                }
                // `InArena` holds the context by value, so only the value form accepts an unsized one.
                None if plan.arena_ast => (
                    syn::parse_quote!(__RecursaContext),
                    Some(syn::parse_quote!(__RecursaContext)),
                ),
                None => (
                    syn::parse_quote!(__RecursaContext),
                    Some(syn::parse_quote!(__RecursaContext: ?::core::marker::Sized)),
                ),
            };
        let context = if plan.arena_ast {
            // The value lives in the arena, so the lifetime of the type is that of the arena.
            let arena = generics.lifetimes().next().map_or_else(
                || {
                    lifetimes.push(syn::parse_quote!('__recursa_arena));
                    syn::parse_quote!('__recursa_arena)
                },
                |parameter| parameter.lifetime.clone(),
            );
            syn::parse_quote!(#facade::InArena<#arena, #context>)
        } else {
            context
        };
        Self {
            lifetimes,
            context_parameter,
            context,
        }
    }

    /// Adds the parameters of the sampler to `generics`.
    fn extend(&self, generics: &mut syn::Generics) {
        let authored = std::mem::take(&mut generics.params);
        generics.params = self
            .lifetimes
            .iter()
            .cloned()
            .chain(authored)
            .chain(self.context_parameter.clone())
            .collect();
    }

    /// Bounds the type parameters that a sampled field reaches.
    fn bound(&self, generics: &mut syn::Generics, facade: &Ident, node: &NodeParsePlan) {
        let context = &self.context;
        for field_type in generic_type_dependencies(node) {
            generics
                .make_where_clause()
                .predicates
                .push(syn::parse_quote!(
                    #field_type: #facade::__private::plausible::Plausible<
                        '__recursa_plausible,
                        #context,
                    >
                ));
        }
    }
}

/// Renders the alias of the authored context, in the module where the author wrote `grammar!`, so
/// that the names in the authored type resolve there.
pub(super) fn render_plausible_context(plan: &EmissionPlan) -> proc_macro2::TokenStream {
    let Some(context) = &plan.plausible.context else {
        return quote!();
    };
    let ty = &context.ty;
    let lifetimes = (0..context.lifetimes).map(crate::source_syntax::plausible_context_lifetime);
    let generics = (context.lifetimes > 0).then(|| quote!(<#(#lifetimes),*>));
    quote! {
        __recursa_if_plausible! {
            #[doc(hidden)]
            pub(crate) type __RecursaPlausibleContext #generics = #ty;
        }
    }
}

/// Renders the `Plausible` implementation of a content token that configures it.
pub(super) fn render_token_plausible(
    plan: &EmissionPlan,
    token: &TokenParsePlan,
) -> proc_macro2::TokenStream {
    let facade = &plan.facade;
    let ident = &token.ident;
    let spelling = &token.arbitrary_spelling;
    let mut generics: syn::Generics = syn::parse_quote!(<'input>);
    let signature = SamplerSignature::new(plan, &generics);
    signature.extend(&mut generics);
    let context = &signature.context;
    let (impl_generics, _, _) = generics.split_for_impl();
    quote! {
        __recursa_if_plausible! {
            impl #impl_generics #facade::__private::plausible::Plausible<
                '__recursa_plausible,
                #context,
            > for super::#ident<'input> {
                fn arbitrary_in(
                    _: &mut #facade::__private::plausible::Unstructured<'__recursa_plausible>,
                    _: &mut #context,
                ) -> #facade::__private::plausible::Result<Self> {
                    Ok(Self::new(#spelling))
                }
            }
        }
    }
}

/// Renders the sampler of one Node.
struct NodeSampler<'plan> {
    /// The complete emission plan.
    plan: &'plan EmissionPlan,
    /// The Node that is sampled.
    node: &'plan NodeParsePlan,
    /// The context type of the sampler.
    context: &'plan Type,
}

impl NodeSampler<'_> {
    /// Renders one random `bool`.
    fn flag(&self) -> proc_macro2::TokenStream {
        let facade = &self.plan.facade;
        quote!(<bool as #facade::__private::plausible::Arbitrary>::arbitrary(input)?)
    }

    /// Renders the sampling of one stored value, through its storage wrappers.
    ///
    /// `rules` is the rejection table of the innermost type. A repetition then keeps only the
    /// items that the parser accepts together.
    fn wrapped(
        &self,
        wrappers: &[FieldWrapper],
        value: &proc_macro2::TokenStream,
        rules: Option<&proc_macro2::TokenStream>,
    ) -> proc_macro2::TokenStream {
        let Some((wrapper, rest)) = wrappers.split_first() else {
            return value.clone();
        };
        let facade = &self.plan.facade;
        let arena = self.plan.arena_ast;
        let inner = self.wrapped(rest, value, rules);
        let more = self.flag();
        match wrapper {
            FieldWrapper::Boxed if arena => {
                quote!(#facade::ArenaBox::new_in(#inner, cx.arena))
            }
            FieldWrapper::Boxed => quote!(::std::boxed::Box::new(#inner)),
            FieldWrapper::Optional => quote! {
                if #more {
                    ::core::option::Option::Some(#inner)
                } else {
                    ::core::option::Option::None
                }
            },
            FieldWrapper::ZeroOrMore => {
                let empty = if arena {
                    quote!(#facade::ArenaVec::new_in(cx.arena))
                } else {
                    quote!(::std::vec::Vec::new())
                };
                let (filter, push) = match rules {
                    Some(rules) => (
                        quote! {
                            let mut __recursa_filter =
                                #facade::__private::RejectionFilter::new(#rules);
                        },
                        quote! {
                            let __recursa_item = #inner;
                            if __recursa_filter.admits(__recursa_item.__recursa_rejection_key()) {
                                __recursa_items.push(__recursa_item);
                            }
                        },
                    ),
                    None => (quote!(), quote!(__recursa_items.push(#inner);)),
                };
                quote! {
                    {
                        let mut __recursa_items = #empty;
                        #filter
                        while #more {
                            #push
                        }
                        __recursa_items
                    }
                }
            }
            FieldWrapper::OneOrMore => {
                let first = |value: proc_macro2::TokenStream| {
                    if arena {
                        quote!(#facade::ArenaVec1::new_in(#value, cx.arena))
                    } else {
                        quote!(#facade::Vec1::new(#value))
                    }
                };
                match rules {
                    Some(rules) => {
                        let first = first(quote!(__recursa_first));
                        quote! {
                            {
                                let mut __recursa_filter =
                                    #facade::__private::RejectionFilter::new(#rules);
                                let mut __recursa_attempts = 0u32;
                                let __recursa_first = loop {
                                    let __recursa_item = #inner;
                                    if __recursa_filter
                                        .admits(__recursa_item.__recursa_rejection_key())
                                    {
                                        break __recursa_item;
                                    }
                                    __recursa_attempts += 1;
                                    if __recursa_attempts
                                        >= #facade::__private::ARBITRARY_REJECTION_ATTEMPTS
                                    {
                                        return Err(
                                            #facade::__private::plausible::Error::IncorrectFormat,
                                        );
                                    }
                                };
                                let mut __recursa_items = #first;
                                while #more {
                                    let __recursa_item = #inner;
                                    if __recursa_filter
                                        .admits(__recursa_item.__recursa_rejection_key())
                                    {
                                        __recursa_items.push(__recursa_item);
                                    }
                                }
                                __recursa_items
                            }
                        }
                    }
                    None => {
                        let first = first(inner.clone());
                        quote! {
                            {
                                let mut __recursa_items = #first;
                                while #more {
                                    __recursa_items.push(#inner);
                                }
                                __recursa_items
                            }
                        }
                    }
                }
            }
        }
    }

    /// Renders the sampling of one field that names a restricted expression.
    fn restricted(
        &self,
        terminal: &Type,
        wrappers: &[FieldWrapper],
        restriction: u16,
        bound: &proc_macro2::TokenStream,
    ) -> proc_macro2::TokenStream {
        let value = quote! {
            <#terminal>::__recursa_plausible_restricted(input, cx, #restriction, #bound)?
        };
        self.wrapped(wrappers, &value, None)
    }

    /// Renders the author's own sampler of one field, when the field declares one.
    fn authored(&self, element: &ElementParsePlan) -> Option<proc_macro2::TokenStream> {
        let ExplorerElementSource::Semantic(field) = element.explorer_source else {
            return None;
        };
        let sampler = self.plan.plausible.samplers.get(&field)?;
        let facade = &self.plan.facade;
        let context = self.context;
        Some(quote! {
            #facade::__private::plausible_with::<#context, _>(input, cx, #sampler)?
        })
    }

    /// Renders the sampling of one field from its projection.
    fn field(&self, projection: &SemanticParseProjection) -> proc_macro2::TokenStream {
        let plan = self.plan;
        let facade = &plan.facade;
        let context = self.context;
        let SemanticParseProjection::Direct {
            terminal,
            terminal_node,
            wrappers,
            restriction,
            explorer_terminal,
            ..
        } = projection
        else {
            return self.flag();
        };
        if let (Some(base), Some(restriction)) = (terminal_node, restriction)
            && restriction_samples(plan, *base, *restriction)
        {
            let bound = quote!(::core::option::Option::None);
            return self.restricted(terminal, wrappers, *restriction, &bound);
        }
        // A token without an implementation of its own has one spelling that matches its pattern.
        if let ExplorerTerminalPlan::Content(token) = explorer_terminal
            && !plan.plausible.omitted_tokens.contains(token)
        {
            let spelling = &plan
                .tokens
                .iter()
                .find(|candidate| candidate.semantic == *token)
                .expect("Content always names a token present in the same plan")
                .arbitrary_spelling;
            return self.wrapped(wrappers, &quote!(<#terminal>::new(#spelling)), None);
        }
        let sampled = quote! {
            <#terminal as #facade::__private::plausible::Plausible<
                '__recursa_plausible,
                #context,
            >>::arbitrary_in(input, cx)
        };
        // A Node with text rules or a hook can run out of attempts. An optional field is then
        // absent, so that a rule which refuses most values does not fail the whole sample.
        if let (Some(node), [FieldWrapper::Optional, rest @ ..]) =
            (terminal_node, wrappers.as_slice())
            && (plan.rejections.struct_rules(*node).is_some() || plan.validations.has_hook(*node))
            && rest
                .iter()
                .all(|wrapper| matches!(wrapper, FieldWrapper::Boxed))
        {
            let more = self.flag();
            let inner = self.wrapped(rest, &quote!(__recursa_value), None);
            return quote! {
                match if #more { #sampled.ok() } else { ::core::option::Option::None } {
                    ::core::option::Option::Some(__recursa_value) => {
                        ::core::option::Option::Some(#inner)
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            };
        }
        let rules = terminal_node
            .filter(|node| plan.rejections.list_rules(*node).is_some())
            .map(|_| quote!(<#terminal>::__recursa_rejection_rules()));
        self.wrapped(wrappers, &quote!(#sampled?), rules.as_ref())
    }

    /// Renders the construction of `target` from its sampled fields, in authored order, so that a
    /// field can depend on what an earlier one wrote to the context.
    fn construct(
        target: proc_macro2::TokenStream,
        style: ResolvedFieldStyle,
        fields: &[(&FieldPlan, proc_macro2::TokenStream)],
    ) -> proc_macro2::TokenStream {
        match style {
            ResolvedFieldStyle::Named => {
                let entries = fields.iter().map(|(field, value)| {
                    let ident = field.ident.as_ref().expect("named field");
                    quote!(#ident: #value)
                });
                quote!(#target { #(#entries),* })
            }
            ResolvedFieldStyle::Unnamed => {
                let values = fields.iter().map(|(_, value)| value);
                quote!(#target(#(#values),*))
            }
            ResolvedFieldStyle::Unit => target,
        }
    }

    /// Renders the choice of one variant among `selected`, and its construction.
    ///
    /// Inside a restricted sampler, `restricted` names the restriction: an operand that the
    /// restriction retypes samples that restriction again, and a leading operand that Pretty
    /// could not parenthesize is sampled below its precedence bound, exactly as in
    /// [`render_node_arbitrary`].
    fn choose(
        &self,
        selected: &[usize],
        restricted: Option<(u16, &PlannedRestriction)>,
    ) -> proc_macro2::TokenStream {
        let plan = self.plan;
        let node = self.node;
        let facade = &plan.facade;
        let context = self.context;
        let variants = trait_variants(&node.body);
        let implausible = |index: usize| {
            plan.unsampled
                .is_implausible(node.node, variants[index].resolved_variant)
        };
        // An enum whose every candidate is implausible still chooses among them.
        let selected = if selected.iter().all(|index| implausible(*index)) {
            selected.to_vec()
        } else {
            selected
                .iter()
                .copied()
                .filter(|index| !implausible(*index))
                .collect()
        };
        if selected.is_empty() {
            return quote!(return Err(#facade::__private::plausible::Error::IncorrectFormat));
        }
        let bounded = restricted.is_some_and(|(index, _)| {
            leading_bounded_restrictions(plan, node).contains(&usize::from(index))
        });
        let offers = selected.iter().enumerate().map(|(choice, &index)| {
            let variant = &variants[index];
            let deep = variant_has_node_element(variant).then(|| quote!(!__recursa_deep));
            let bound = variant
                .declared_precedence
                .filter(|_| bounded)
                .map(|level| {
                    let level = level.ordinal;
                    quote! {
                        !__recursa_bound.is_some_and(|(candidate, tie)| {
                            #level < candidate || (#level == candidate && tie)
                        })
                    }
                });
            let when = plan
                .plausible
                .conditions
                .get(&(node.node, variant.resolved_variant))
                .map(|condition| {
                    quote!(#facade::__private::plausible_when::<#context>(cx, #condition))
                });
            let conditions = [deep, bound, when]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>();
            let offer = quote! {
                __recursa_open[__recursa_len] = #choice;
                __recursa_len += 1;
            };
            if conditions.is_empty() {
                offer
            } else {
                quote!(if #(#conditions)&&* { #offer })
            }
        });
        let arms = selected.iter().enumerate().map(|(choice, &index)| {
            let variant = &variants[index];
            let raw = restricted_edges(variant, node.node);
            let fields = variant
                .elements
                .iter()
                .enumerate()
                .filter_map(|(element_index, element)| {
                    let ElementParseKind::Semantic { field, projection } = &element.kind else {
                        return None;
                    };
                    if let Some(value) = self.authored(element) {
                        return Some((field, value));
                    }
                    let retyped = restricted.filter(|(_, restriction)| {
                        raw.first == Some(element_index)
                            || (raw.last == Some(element_index) && !restriction.leading_only)
                    });
                    let value = match (retyped, projection.as_ref()) {
                        (
                            Some((restriction, _)),
                            SemanticParseProjection::Direct {
                                terminal, wrappers, ..
                            },
                        ) => {
                            let bound = if bounded && raw.first == Some(element_index) {
                                let position =
                                    DeclaredOperandPosition::classify(true, raw.last == raw.first);
                                let (_, next) = pretty_declared_operand_bound(
                                    variant.declared_precedence,
                                    position,
                                );
                                render_sampled_leading_bound(next)
                            } else {
                                quote!(::core::option::Option::None)
                            };
                            self.restricted(terminal, wrappers, restriction, &bound)
                        }
                        _ => self.field(projection),
                    };
                    Some((field, value))
                })
                .collect::<Vec<_>>();
            let ident = &variant.ident;
            let value = Self::construct(quote!(Self::#ident), variant.style, &fields);
            quote!(#choice => #value)
        });
        let count = selected.len();
        // Past the depth limit only a variant without a child Node is a choice. An enum with none
        // reports that the input has no more data, so that sampling always ends.
        quote! {
            {
                let __recursa_deep =
                    __recursa_depth >= #facade::__private::ARBITRARY_MAX_DEPTH;
                let mut __recursa_open = [0usize; #count];
                let mut __recursa_len = 0usize;
                #(#offers)*
                if __recursa_len == 0 {
                    return Err(if __recursa_deep {
                        #facade::__private::plausible::Error::NotEnoughData
                    } else {
                        #facade::__private::plausible::Error::IncorrectFormat
                    });
                }
                match __recursa_open[input.choose_index(__recursa_len)?] {
                    #(#arms,)*
                    _ => unreachable!("the plausible variant index is in range"),
                }
            }
        }
    }

    /// Reports whether sampling can choose one variant of the Node.
    fn samples_variant(&self, variant: &VariantParsePlan) -> bool {
        let variant = variant.resolved_variant;
        !self
            .plan
            .validations
            .refuses_variant(self.node.node, variant)
            && !self.plan.unsampled.omits(self.node.node, variant)
    }

    /// Renders the value of the Node.
    fn body(&self) -> proc_macro2::TokenStream {
        let sampled = match &self.node.body {
            NodeBodyPlan::Struct { style, elements } => {
                let fields = elements
                    .iter()
                    .filter_map(|element| {
                        let ElementParseKind::Semantic { field, projection } = &element.kind else {
                            return None;
                        };
                        let value = self
                            .authored(element)
                            .unwrap_or_else(|| self.field(projection));
                        Some((field, value))
                    })
                    .collect::<Vec<_>>();
                Self::construct(quote!(Self), *style, &fields)
            }
            NodeBodyPlan::Enum { .. } => {
                let selected = trait_variants(&self.node.body)
                    .iter()
                    .enumerate()
                    .filter(|(_, variant)| self.samples_variant(variant))
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                self.choose(&selected, None)
            }
        };
        self.admitted(sampled)
    }

    /// Renders the sampling of a value that the parser accepts: a value that a text rule or a
    /// validation hook refuses is sampled again, up to the limit on attempts.
    fn admitted(&self, sampled: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        let facade = &self.plan.facade;
        let value = format_ident!("__recursa_sampled");
        let rules = self.plan.rejections.struct_rules(self.node.node).map(|_| {
            quote! {
                !#facade::__private::RejectionFilter::new(Self::__recursa_rejection_rules())
                    .admits(#value.__recursa_rejection_key())
            }
        });
        let refusals = rules
            .into_iter()
            .chain(render_hook_refusal(self.plan, self.node, &value))
            .collect::<Vec<_>>();
        if refusals.is_empty() {
            return sampled;
        }
        quote! {
            {
                let mut __recursa_attempts = 0u32;
                loop {
                    let #value = #sampled;
                    let __recursa_refused = #(#refusals)||*;
                    if !__recursa_refused {
                        break #value;
                    }
                    __recursa_attempts += 1;
                    if __recursa_attempts >= #facade::__private::ARBITRARY_REJECTION_ATTEMPTS {
                        return Err(#facade::__private::plausible::Error::IncorrectFormat);
                    }
                }
            }
        }
    }

    /// Renders one arm for each restricted expression of the Node, or nothing when none samples.
    fn restricted_arms(&self) -> Option<Vec<proc_macro2::TokenStream>> {
        let node = self.node;
        let restrictions = self.plan.restrictions.of(node.node);
        let samples = matches!(node.body, NodeBodyPlan::Enum { .. })
            && restrictions
                .iter()
                .any(|restriction| restriction.admitted.contains(&true));
        samples.then(|| {
            let variants = trait_variants(&node.body);
            restrictions
                .iter()
                .enumerate()
                .map(|(index, restriction)| {
                    let index = u16::try_from(index).expect("a restriction index fits u16");
                    // The grouping is the last admission and no variant of the enum.
                    let selected = variants
                        .iter()
                        .enumerate()
                        .filter(|(variant, planned)| {
                            restriction.admitted.get(*variant) == Some(&true)
                                && self.samples_variant(planned)
                        })
                        .map(|(variant, _)| variant)
                        .collect::<Vec<_>>();
                    let body = self.admitted(self.choose(&selected, Some((index, restriction))));
                    quote!(#index => #body)
                })
                .collect()
        })
    }
}

/// Renders the `Plausible` implementation of one Node, and the sampler of its restricted
/// expressions when it has any.
pub(super) fn render_node_plausible(
    plan: &EmissionPlan,
    node: &NodeParsePlan,
) -> proc_macro2::TokenStream {
    let facade = &plan.facade;
    let node_ident = &node.ident;
    let signature = SamplerSignature::new(plan, &node.generics);
    let context = &signature.context;
    let sampler = NodeSampler {
        plan,
        node,
        context,
    };
    let mut generics = node.generics.clone();
    signature.extend(&mut generics);
    signature.bound(&mut generics, facade, node);
    let (impl_generics, _, where_clause) = generics.split_for_impl();
    let (node_generics, type_generics, node_where) = node.generics.split_for_impl();
    let body = sampler.body();
    let depth = quote! {
        let _ = (&input, &cx);
        let (__recursa_depth_guard, __recursa_depth) =
            #facade::__private::ArbitraryDepthGuard::enter();
        let _ = (&__recursa_depth_guard, __recursa_depth);
    };
    let restricted = sampler.restricted_arms().map(|arms| {
        // The parameters of the context belong to the method: an inherent implementation can't
        // have a type parameter that its type does not name.
        let mut method = syn::Generics::default();
        signature.extend(&mut method);
        signature.bound(&mut method, facade, node);
        let (method_generics, _, method_where) = method.split_for_impl();
        quote! {
            impl #node_generics #node_ident #type_generics #node_where {
                /// Samples a value of one restricted expression of this enum. `__recursa_bound`
                /// is the precedence bound of a value that Pretty could not parenthesize.
                #[doc(hidden)]
                #[allow(dead_code)]
                pub(crate) fn __recursa_plausible_restricted #method_generics (
                    input: &mut #facade::__private::plausible::Unstructured<'__recursa_plausible>,
                    cx: &mut #context,
                    restriction: u16,
                    __recursa_bound: ::core::option::Option<(u32, bool)>,
                ) -> #facade::__private::plausible::Result<Self> #method_where {
                    let _ = __recursa_bound;
                    #depth
                    Ok(match restriction {
                        #(#arms,)*
                        _ => unreachable!("the restriction index is in range"),
                    })
                }
            }
        }
    });
    quote! {
        __recursa_if_plausible! {
            impl #impl_generics #facade::__private::plausible::Plausible<
                '__recursa_plausible,
                #context,
            > for #node_ident #type_generics #where_clause {
                fn arbitrary_in(
                    input: &mut #facade::__private::plausible::Unstructured<'__recursa_plausible>,
                    cx: &mut #context,
                ) -> #facade::__private::plausible::Result<Self> {
                    #depth
                    Ok(#body)
                }
            }
            #restricted
        }
    }
}

/// Renders the rejection key and table that a sampled list or struct reads.
///
/// They come from the type that declares the rules, also when its author writes `Plausible` by
/// hand, because a generated list of that type still filters its items.
pub(super) fn render_plausible_rejections(
    plan: &EmissionPlan,
    node: &NodeParsePlan,
) -> proc_macro2::TokenStream {
    let samples = plan.nodes.iter().any(|candidate| {
        candidate
            .configured_traits
            .contains(&ConfiguredTraitRecipe::Plausible)
    });
    if !samples {
        return quote!();
    }
    let name = |node: NodeId| super::table_driven::nested_node_path(plan, node);
    super::rejections::render_arbitrary_support(
        plan,
        node,
        &super::rejections::NestedNaming::Value(&name),
    )
    .unwrap_or_else(|error| quote!(::core::compile_error!(#error);))
}
