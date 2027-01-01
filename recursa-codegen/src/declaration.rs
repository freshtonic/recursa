#![deny(missing_docs, clippy::missing_docs_in_private_items)]

//! Parsing and representation-specific lowering for `ast_node!` declarations.
//!
//! This module owns the declaration-only macro language. It expands a recognized
//! invocation exactly once into ordinary Rust items so the established resolver
//! remains the single parser and name-resolution path for Node semantics.

use std::collections::BTreeSet;
use std::ops::Range;

use proc_macro2::Span;
use syn::ext::IdentExt as _;
use syn::spanned::Spanned as _;
use syn::visit::Visit as _;
use syn::visit_mut::VisitMut as _;
use syn::{Attribute, GenericParam, Item, ItemMacro, Meta, Type, Visibility, parse_quote_spanned};

use crate::source_syntax::{
    CargoCfgSnapshot, ClassifySyntax, RejectRuleSyntax, configured_attribute_metas, span_range,
};

/// Name of the variant that analysis adds to an enum with `#[group(prefix(OPEN), suffix(CLOSE))]`.
///
/// Analysis sees the grouping as an ordinary enclosure variant, so token resolution, conflict
/// reports, restrictions, diagrams and the enclosure proof need no second path for it. The
/// emitted enum has no such variant, the parser never builds one, and generated code never
/// matches one. It is always the last variant, so it moves no index of an authored variant.
pub(crate) const GROUPING_VARIANT: &str = "__RecursaGroup";

/// Name of the [`GROUPING_VARIANT`] of an enum whose grouping says `redundant = keep`: Pretty
/// writes every grouping of the source again, and not only the ones that precedence needs. The
/// name carries the option through analysis, so two enums that differ in it stay different.
pub(crate) const KEPT_GROUPING_VARIANT: &str = "__RecursaKeptGroup";

/// Reports whether a variant name is the one that analysis gives to a grouping.
pub(crate) fn is_grouping_variant(name: &str) -> bool {
    name == GROUPING_VARIANT || name == KEPT_GROUPING_VARIANT
}

/// Start of the name of each variant that analysis adds to an enum for a refused form,
/// `#[refused(syntax(...), ...)]`. The position of the declaration follows it.
///
/// Analysis sees a refused form as an ordinary variant that `#[reject(variant(...))]` refuses, so
/// its syntax takes its place in the LR tables. Its reduce builds no value, and the generated
/// enum has no variant for it.
pub(crate) const REFUSED_FORM_PREFIX: &str = "__RecursaRefused";

/// Reports whether a variant name is one that analysis gives to a refused form.
pub(crate) fn is_refused_form(name: &str) -> bool {
    name.starts_with(REFUSED_FORM_PREFIX)
}

/// Reports whether analysis added a variant that the generated enum does not have: a refused form
/// or the grouping. Such variants follow every authored one, and the grouping is the last.
pub(crate) fn is_variantless(name: &str) -> bool {
    is_grouping_variant(name) || is_refused_form(name)
}

/// Metadata retained when one declaration item replaces its enclosing macro invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeclarationOrigin {
    /// Authored range of the outer invocation used as the generated loader replacement anchor.
    pub(crate) invocation_range: Range<u32>,
    /// Exact concrete declaration produced for the selected nested representation.
    pub(crate) concrete_item: Item,
    /// Number of authored abstract container markers on each field in source order.
    pub(crate) field_marker_ranges: Vec<Vec<Range<u32>>>,
    /// The authored `#[restricts(Base)]` body when this declaration is a restricted expression
    /// (`docs/declared-precedence.md`, "Restricted expressions"), which expands to a type alias
    /// for its base rather than to a Node.
    pub(crate) restriction: Option<DeclarationRestriction>,
    /// Names of the enum variants this build's configuration removed, in authored order.
    ///
    /// A `#[reject(...)]` rule names variants, and a build that removes one must make the author
    /// gate the rule rather than silently drop it (`docs/declared-rejections.md`). The resolved
    /// enum holds only its surviving variants, so the removed names are recorded here.
    pub(crate) removed_variants: Vec<String>,
}

/// The authored body of one `#[restricts(Base)]` declaration, retained exactly as written so
/// that source-model lowering can validate it against the resolved base and report each failure
/// at the authored range rather than at the expanded alias.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeclarationRestriction {
    /// Authored range of the declared identifier, the primary label of a restriction error.
    pub(crate) range: Range<u32>,
    /// Authored range of the base named by the attribute.
    pub(crate) base_range: Range<u32>,
    /// The admitted base variants, in authored order.
    pub(crate) variants: Vec<DeclarationRestrictedVariant>,
    /// Whether the declaration was an enum; a struct names no base variants.
    pub(crate) enumerated: bool,
    /// Whether the author wrote `#[restricts(Base, leading)]`: only an operand that leads a rule
    /// is retyped, and one that ends a rule keeps the base.
    pub(crate) leading_only: bool,
    /// Whether the author wrote `#[restricts(Base, ungrouped)]`: the grouping that the base
    /// declares with `#[group(...)]` is refused. Without it, the restriction admits the grouping.
    pub(crate) ungrouped: bool,
    /// Every other attribute the author wrote on the declaration, by path and range. A
    /// restriction is a nonterminal, not a type, so it configures nothing and each of these is
    /// an authoring error reported by source-model lowering.
    pub(crate) configured: Vec<(String, Range<u32>)>,
}

/// One name listed by a `#[restricts(Base)]` declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DeclarationRestrictedVariant {
    /// The authored name, which must be a variant of the base.
    pub(crate) name: String,
    /// Authored range of the name.
    pub(crate) range: Range<u32>,
    /// Whether the author wrote fields after the name, which a restriction never admits.
    pub(crate) has_fields: bool,
}

/// Result of expanding declarations in one logical module.
#[derive(Clone, Debug)]
pub(crate) struct DeclarationExpansion {
    /// Ordinary items, including the concrete replacements for declaration invocations.
    pub(crate) items: Vec<Item>,
    /// Declaration metadata keyed by the declared type name.
    pub(crate) origins: Vec<(String, DeclarationOrigin)>,
    /// Syntax failures attributed to their authored spans.
    pub(crate) errors: Vec<syn::Error>,
}

/// Parsed declaration items paired with per-field abstract marker ranges and, for a restricted
/// expression, the authored `#[restricts(Base)]` body its alias replaced.
type ParsedDeclarations = Vec<(
    Item,
    Vec<Vec<Range<u32>>>,
    Option<DeclarationRestriction>,
    Vec<String>,
)>;

/// Expands every recognized declaration invocation in one logical module.
#[cfg(test)]
pub(crate) fn expand_declarations(
    items: &[Item],
    facade: &str,
    arena_ast: bool,
    cfg: &CargoCfgSnapshot,
) -> DeclarationExpansion {
    expand_declarations_with_aliases(items, facade, arena_ast, cfg, &BTreeSet::new())
}

/// Expands declarations with macro aliases resolved through selected-tree re-exports.
pub(crate) fn expand_declarations_with_aliases(
    items: &[Item],
    facade: &str,
    arena_ast: bool,
    cfg: &CargoCfgSnapshot,
    additional_aliases: &BTreeSet<String>,
) -> DeclarationExpansion {
    let mut aliases = ast_node_aliases(items, facade, cfg);
    aliases.extend(additional_aliases.iter().cloned());
    let mut expanded = Vec::new();
    let mut origins = Vec::new();
    let mut errors = Vec::new();
    for item in items {
        let Item::Macro(item_macro) = item else {
            expanded.push(item.clone());
            continue;
        };
        match configured_attribute_metas(&item_macro.attrs, cfg) {
            Ok(None) => {
                expanded.push(item.clone());
                continue;
            }
            Err(error) => {
                errors.push(syn::Error::new(item_macro.span(), error.message));
                continue;
            }
            Ok(Some(_)) => {}
        }
        if let Some(ident) = &item_macro.ident {
            // `macro_rules!` has textual scope: only later invocations are shadowed.
            aliases.remove(&ident.unraw().to_string());
            expanded.push(item.clone());
            continue;
        }
        if !is_ast_node_invocation(item_macro, facade, &aliases) {
            expanded.push(item.clone());
            continue;
        }
        match parse_declaration_items(item_macro, facade, arena_ast, cfg) {
            Ok(items) => {
                let invocation_range = span_range(item_macro.mac.path.span());
                for (concrete_item, field_marker_ranges, restriction, removed_variants) in items {
                    let name =
                        item_name(&concrete_item).expect("declaration parser emits named items");
                    let mut emitted_item = concrete_item.clone();
                    prepare_emitted_item(&mut emitted_item, cfg);
                    origins.push((
                        name,
                        DeclarationOrigin {
                            invocation_range: invocation_range.clone(),
                            concrete_item: emitted_item,
                            field_marker_ranges,
                            restriction,
                            removed_variants,
                        },
                    ));
                    expanded.push(concrete_item);
                }
            }
            Err(error) => errors.push(error),
        }
    }
    DeclarationExpansion {
        items: expanded,
        origins,
        errors,
    }
}

/// Removes analyzer-owned attributes from the concrete Rust declaration payload.
fn prepare_emitted_item(item: &mut Item, cfg: &CargoCfgSnapshot) {
    let attrs = match item {
        Item::Struct(item) => &mut item.attrs,
        Item::Enum(item) => &mut item.attrs,
        _ => return,
    };
    let _ = attrs.pop();
    configure_emitted_attributes(attrs, cfg);
    remove_variantless_alternatives(item);
    match item {
        Item::Struct(item) => {
            let fields = std::mem::replace(&mut item.fields, syn::Fields::Unit);
            item.fields = configure_fields(fields, cfg);
        }
        Item::Enum(item) => {
            item.variants = std::mem::take(&mut item.variants)
                .into_iter()
                .filter_map(|mut variant| {
                    configure_emitted_attributes(&mut variant.attrs, cfg).then(|| {
                        let fields = std::mem::replace(&mut variant.fields, syn::Fields::Unit);
                        variant.fields = configure_fields(fields, cfg);
                        variant
                    })
                })
                .collect();
        }
        _ => {}
    }
}

/// Applies cfg selection and retains Rust attributes while consuming grammar annotations.
///
/// `pratt` and `greedy` are removed authoring surfaces the list still consumes, so that the
/// source-aware migration diagnostic reaches the author instead of Rust's unknown-attribute
/// error (`docs/declared-precedence.md`). `flat` is consumed for the same reason: it selected
/// storage of the removed Flat AST, and its migration diagnostic must win. `reject` and
/// `classify` are consumed here too, and they are the
/// consumed attributes that leave something behind: one generated documentation line stating the
/// declaration's rejection rules and its classifications (`docs/declared-rejections.md`).
fn configure_emitted_attributes(attrs: &mut Vec<Attribute>, cfg: &CargoCfgSnapshot) -> bool {
    let Ok(Some(metas)) = configured_attribute_metas(attrs, cfg) else {
        attrs.clear();
        return false;
    };
    let rejections = metas
        .iter()
        .filter(|meta| meta.path().is_ident("reject") || meta.path().is_ident("classify"))
        .cloned()
        .collect::<Vec<_>>();
    *attrs = metas
        .into_iter()
        .filter(|meta| {
            !matches!(
                meta.path().get_ident().map(ToString::to_string).as_deref(),
                Some(
                    "lex"
                        | "node"
                        | "tok"
                        | "token"
                        | "prefix"
                        | "suffix"
                        | "prefix_each"
                        | "suffix_each"
                        | "presence"
                        | "sep"
                        | "parse"
                        | "pratt"
                        | "spanned"
                        | "pretty"
                        | "flat"
                        | "greedy"
                        | "omit"
                        | "implausible"
                        | "plausible"
                        | "restricts"
                        | "config"
                        | "reject"
                        | "classify"
                        | "validate"
                        | "meta"
                )
            )
        })
        .map(|meta| syn::parse_quote_spanned!(meta.span()=> #[#meta]))
        .collect();
    attrs.extend(documented_rejection_rules(&rejections));
    true
}

/// Renders the one generated documentation line that lists a declaration's rejection rules.
///
/// A rejection rule is part of what the declared type means, so the rustdoc of the type states
/// it. Nothing else about generated documentation changes: the rule carries no diagram, no
/// rendering and no view (`docs/declared-rejections.md`).
fn documented_rejection_rules(rejections: &[Meta]) -> Option<Attribute> {
    let rules = rejections
        .iter()
        .filter(|meta| meta.path().is_ident("reject"))
        .filter_map(|meta| RejectRuleSyntax::from_meta(meta).ok())
        .map(|rule| format!("{} ({})", rule.check.describe(), rule.message))
        .collect::<Vec<_>>();
    let classifications = rejections
        .iter()
        .filter(|meta| meta.path().is_ident("classify"))
        .filter_map(|meta| ClassifySyntax::from_meta(meta).ok())
        .flat_map(|classify| {
            classify
                .texts
                .into_iter()
                .map(move |text| {
                    format!(
                        "`{}` named `{}` counts as `{}`",
                        classify.variant.as_deref().unwrap_or_default(),
                        text.text,
                        text.label
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    if rules.is_empty() && classifications.is_empty() {
        return None;
    }
    let mut documentation = String::new();
    if !rules.is_empty() {
        documentation.push_str(&format!(" Rejection rules: {}.", rules.join("; ")));
    }
    if !classifications.is_empty() {
        documentation.push_str(&format!(" Classification: {}.", classifications.join("; ")));
    }
    Some(parse_quote_spanned!(Span::call_site()=> #[doc = #documentation]))
}

/// Filters cfg-inactive fields and configures each retained field attribute list.
fn configure_fields(fields: syn::Fields, cfg: &CargoCfgSnapshot) -> syn::Fields {
    match fields {
        syn::Fields::Named(mut fields) => {
            fields.named = fields
                .named
                .into_iter()
                .filter_map(|mut field| {
                    configure_emitted_attributes(&mut field.attrs, cfg).then_some(field)
                })
                .collect();
            syn::Fields::Named(fields)
        }
        syn::Fields::Unnamed(mut fields) => {
            fields.unnamed = fields
                .unnamed
                .into_iter()
                .filter_map(|mut field| {
                    configure_emitted_attributes(&mut field.attrs, cfg).then_some(field)
                })
                .collect();
            syn::Fields::Unnamed(fields)
        }
        syn::Fields::Unit => syn::Fields::Unit,
    }
}

/// Collects ordinary imports and renames of the configured facade's outer macro.
fn ast_node_aliases(items: &[Item], facade: &str, cfg: &CargoCfgSnapshot) -> BTreeSet<String> {
    let mut aliases = BTreeSet::new();
    for item in items {
        let Item::Use(item_use) = item else { continue };
        if !matches!(
            configured_attribute_metas(&item_use.attrs, cfg),
            Ok(Some(_))
        ) {
            continue;
        }
        collect_use_alias(&item_use.tree, &mut Vec::new(), facade, &mut aliases);
    }
    aliases
}

/// Recursively finds `use facade::ast_node [as local]` leaves.
fn collect_use_alias(
    tree: &syn::UseTree,
    prefix: &mut Vec<String>,
    facade: &str,
    aliases: &mut BTreeSet<String>,
) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.unraw().to_string());
            collect_use_alias(&path.tree, prefix, facade, aliases);
            prefix.pop();
        }
        syn::UseTree::Name(name) => {
            if prefix == &[facade.to_owned()] && name.ident == "ast_node" {
                aliases.insert("ast_node".to_owned());
            }
        }
        syn::UseTree::Rename(rename) => {
            if prefix == &[facade.to_owned()] && rename.ident == "ast_node" {
                aliases.insert(rename.rename.unraw().to_string());
            }
        }
        syn::UseTree::Group(group) => {
            for item in &group.items {
                collect_use_alias(item, prefix, facade, aliases);
            }
        }
        syn::UseTree::Glob(_) => {
            if prefix == &[facade.to_owned()] {
                aliases.insert("ast_node".to_owned());
            }
        }
    }
}

/// Reports whether a macro path is a qualified or imported `ast_node!` spelling.
fn is_ast_node_invocation(item: &ItemMacro, facade: &str, aliases: &BTreeSet<String>) -> bool {
    let segments = item
        .mac
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect::<Vec<_>>();
    matches!(segments.as_slice(), [root, name] if root == facade && name == "ast_node")
        || matches!(segments.as_slice(), [name] if aliases.contains(name))
}

/// Parses an invocation and lowers its fixed inner marker syntax.
fn parse_declaration_items(
    invocation: &ItemMacro,
    facade: &str,
    arena_ast: bool,
    cfg: &CargoCfgSnapshot,
) -> syn::Result<ParsedDeclarations> {
    let file: syn::File = syn::parse2(invocation.mac.tokens.clone())?;
    if file.items.is_empty() {
        return Err(syn::Error::new(
            invocation.mac.tokens.span(),
            "`ast_node!` requires at least one struct or enum declaration",
        ));
    }
    let mut declarations = Vec::new();
    for mut item in file.items {
        if !matches!(item, Item::Struct(_) | Item::Enum(_)) {
            return Err(syn::Error::new(
                item.span(),
                "`ast_node!` accepts only struct and enum declarations",
            ));
        }
        let authored_variants = declared_variant_names(&item);
        if !configure_declaration_item(&mut item, cfg)? {
            continue;
        }
        let active_variants = declared_variant_names(&item);
        add_refused_forms(&mut item)?;
        add_grouping_variant(&mut item)?;
        let removed_variants = authored_variants
            .into_iter()
            .filter(|name| !active_variants.contains(name))
            .collect::<Vec<_>>();
        if let Some(restriction) = restriction_syntax(&item)? {
            declarations.push((
                restriction_alias(&item)?,
                Vec::new(),
                Some(restriction),
                removed_variants,
            ));
            continue;
        }
        let marker_ranges = active_item_fields(&item, cfg)
            .into_iter()
            .map(|field| type_marker_ranges(&field.ty))
            .collect();
        prepare_item(&mut item, facade, arena_ast)?;
        declarations.push((item, marker_ranges, None, removed_variants));
    }
    Ok(declarations)
}

/// Replaces each `#[refused(syntax(...), ...)]` on an enum by a variant with that syntax and a
/// `#[reject(variant(...), ...)]` rule that refuses it with the declaration's message data.
///
/// A restricted expression declares no syntax of its own, so it takes no refused form.
fn add_refused_forms(item: &mut Item) -> syn::Result<()> {
    let attrs = match &mut *item {
        Item::Struct(item) => &mut item.attrs,
        Item::Enum(item) => &mut item.attrs,
        _ => return Ok(()),
    };
    let restricted = attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("restricts"));
    let (refused, kept) = std::mem::take(attrs)
        .into_iter()
        .partition::<Vec<_>, _>(|attribute| attribute.path().is_ident("refused"));
    *attrs = kept;
    let Some(first) = refused.first() else {
        return Ok(());
    };
    let item = match item {
        Item::Enum(item) if !restricted => item,
        _ => {
            return Err(syn::Error::new(
                first.span(),
                "#[refused(...)] belongs on an enum Node: it gives the enum a form that the parser \
                 matches and refuses",
            ));
        }
    };
    for (index, attribute) in refused.iter().enumerate() {
        let entries = attribute.parse_args_with(
            syn::punctuated::Punctuated::<Meta, syn::Token![,]>::parse_terminated,
        )?;
        let mut syntax = None;
        let mut parse = Vec::new();
        let mut description = Vec::new();
        for entry in entries {
            match entry {
                Meta::List(list) if list.path.is_ident("syntax") && syntax.is_none() => {
                    syntax = Some(list);
                }
                Meta::List(list) if list.path.is_ident("parse") => parse.push(list),
                Meta::NameValue(_) => description.push(entry),
                other => {
                    return Err(syn::Error::new(
                        other.span(),
                        "#[refused(...)] accepts one `syntax(...)`, then `message`, `cite`, `code`, \
                         `hint`, `at` and `parse(...)`",
                    ));
                }
            }
        }
        let syntax = syntax
            .filter(|syntax| !syntax.tokens.is_empty())
            .ok_or_else(|| {
                syn::Error::new(
                    attribute.span(),
                    "#[refused(...)] needs `syntax(...)` with the fields of the form, written as the \
                     fields of a tuple variant",
                )
            })?;
        let name = syn::Ident::new(&format!("{REFUSED_FORM_PREFIX}{index}"), attribute.span());
        let rule: Attribute = syn::parse_quote_spanned!(attribute.span()=>
            #[reject(variant(#name), #(#description),*)]
        );
        if let Err(error) = RejectRuleSyntax::from_meta(&rule.meta) {
            return Err(syn::Error::new(
                attribute.span(),
                error.message.replacen("reject", "refused", 1),
            ));
        }
        item.attrs.push(rule);
        let fields = syntax.tokens;
        item.variants
            .push(syn::parse2(quote::quote!(#(#[#parse])* #name(#fields)))?);
    }
    Ok(())
}

/// Replaces `#[group(prefix(OPEN), suffix(CLOSE))]` on an enum by its [`GROUPING_VARIANT`].
///
/// A restricted expression keeps the attribute: it configures a type, which a restriction is not,
/// and source-model lowering reports it with the other such attributes.
fn add_grouping_variant(item: &mut Item) -> syn::Result<()> {
    let attrs = match &mut *item {
        Item::Struct(item) => &mut item.attrs,
        Item::Enum(item) => &mut item.attrs,
        _ => return Ok(()),
    };
    if attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("restricts"))
    {
        return Ok(());
    }
    let groups = attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("group"))
        .cloned()
        .collect::<Vec<_>>();
    attrs.retain(|attribute| !attribute.path().is_ident("group"));
    let Some(group) = groups.first() else {
        return Ok(());
    };
    if let Some(second) = groups.get(1) {
        return Err(syn::Error::new(
            second.span(),
            "an enum Node accepts at most one #[group(...)]",
        ));
    }
    let Item::Enum(item) = item else {
        return Err(syn::Error::new(
            group.span(),
            "#[group(...)] belongs on an enum Node: it lets a value of the enum stand between \
             two fixed tokens without a variant for them",
        ));
    };
    let GroupArguments {
        open,
        close,
        keep_redundant,
    } = group.parse_args()?;
    let name = if keep_redundant {
        KEPT_GROUPING_VARIANT
    } else {
        GROUPING_VARIANT
    };
    let name = syn::Ident::new(name, group.span());
    item.variants.push(syn::parse_quote_spanned!(group.span()=>
        #[omit(Arbitrary)]
        #name(#[prefix(#open)] #[suffix(#close)] boxed!(Self))
    ));
    Ok(())
}

/// Removes the grouping and the refused forms from the enum that generation emits.
fn remove_variantless_alternatives(item: &mut Item) {
    if let Item::Enum(item) = item {
        while item
            .variants
            .last()
            .is_some_and(|variant| is_variantless(&variant.ident.to_string()))
        {
            item.variants.pop();
            item.variants.pop_punct();
        }
    }
}

/// The arguments of `#[group(prefix(OPEN), suffix(CLOSE))]`, with the option `redundant` after them.
struct GroupArguments {
    /// The fixed token before the value.
    open: syn::Ident,
    /// The fixed token after the value.
    close: syn::Ident,
    /// Whether the author wrote `redundant = keep`. The default is `redundant = drop`.
    keep_redundant: bool,
}

impl syn::parse::Parse for GroupArguments {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let start = input.span();
        let mut open = None;
        let mut close = None;
        let mut redundant = None;
        while !input.is_empty() {
            let name = syn::Ident::parse_any(input)?;
            let word = name.to_string();
            let repeated = match word.as_str() {
                "prefix" | "suffix" if input.peek(syn::token::Paren) => {
                    let content;
                    syn::parenthesized!(content in input);
                    let token = syn::Ident::parse_any(&content)
                        .ok()
                        .filter(|_| content.is_empty())
                        .ok_or_else(|| {
                            syn::Error::new(
                                name.span(),
                                format!("`{word}(...)` of #[group(...)] names one fixed token"),
                            )
                        })?;
                    let side = if word == "prefix" {
                        &mut open
                    } else {
                        &mut close
                    };
                    side.replace(token).is_some()
                }
                "redundant" => {
                    let value = input
                        .parse::<syn::Token![=]>()
                        .and_then(|_| input.parse::<syn::Ident>());
                    let keep = match value.map(|value| value.to_string()).as_deref() {
                        Ok("keep") => true,
                        Ok("drop") => false,
                        _ => {
                            return Err(syn::Error::new(
                                name.span(),
                                "write `redundant = keep` or `redundant = drop`",
                            ));
                        }
                    };
                    redundant.replace(keep).is_some()
                }
                _ => {
                    return Err(syn::Error::new(
                        name.span(),
                        "write #[group(prefix(OPEN), suffix(CLOSE))], with `redundant = keep` \
                         after them to keep redundant pairs; #[group(OPEN, this, CLOSE)] has been \
                         removed",
                    ));
                }
            };
            if repeated {
                return Err(syn::Error::new(
                    name.span(),
                    format!("#[group(...)] accepts `{word}` once"),
                ));
            }
            if !input.is_empty() {
                input.parse::<syn::Token![,]>()?;
            }
        }
        let (Some(open), Some(close)) = (open, close) else {
            return Err(syn::Error::new(
                start,
                "#[group(prefix(OPEN), suffix(CLOSE))] needs a token on each side",
            ));
        };
        Ok(Self {
            open,
            close,
            keep_redundant: redundant.unwrap_or(false),
        })
    }
}

/// Returns the names of one declaration's enum variants, in authored order.
fn declared_variant_names(item: &Item) -> Vec<String> {
    match item {
        Item::Enum(item) => item
            .variants
            .iter()
            .map(|variant| variant.ident.unraw().to_string())
            .collect(),
        _ => Vec::new(),
    }
}

/// Selects cfg-active declarations, variants, fields, and cfg_attr expansions before validation.
fn configure_declaration_item(item: &mut Item, cfg: &CargoCfgSnapshot) -> syn::Result<bool> {
    let attrs = match item {
        Item::Struct(item) => &mut item.attrs,
        Item::Enum(item) => &mut item.attrs,
        _ => return Ok(false),
    };
    if !configure_source_attributes(attrs, cfg)? {
        return Ok(false);
    }
    match item {
        Item::Struct(item) => {
            let fields = std::mem::replace(&mut item.fields, syn::Fields::Unit);
            item.fields = configure_source_fields(fields, cfg)?;
        }
        Item::Enum(item) => {
            let mut variants = syn::punctuated::Punctuated::new();
            for mut variant in std::mem::take(&mut item.variants) {
                if configure_source_attributes(&mut variant.attrs, cfg)? {
                    let fields = std::mem::replace(&mut variant.fields, syn::Fields::Unit);
                    variant.fields = configure_source_fields(fields, cfg)?;
                    variants.push(variant);
                }
            }
            item.variants = variants;
        }
        _ => {}
    }
    Ok(true)
}

/// Expands cfg_attr and reports whether one attributed declaration component is active.
fn configure_source_attributes(
    attrs: &mut Vec<Attribute>,
    cfg: &CargoCfgSnapshot,
) -> syn::Result<bool> {
    let configured = configured_attribute_metas(attrs, cfg).map_err(|error| {
        syn::Error::new(
            attrs.first().map_or_else(Span::call_site, Attribute::span),
            error.message,
        )
    })?;
    let Some(metas) = configured else {
        attrs.clear();
        return Ok(false);
    };
    *attrs = metas
        .into_iter()
        .map(|meta| syn::parse_quote_spanned!(meta.span()=> #[#meta]))
        .collect();
    Ok(true)
}

/// Filters cfg-inactive fields before declaration-language validation.
fn configure_source_fields(
    fields: syn::Fields,
    cfg: &CargoCfgSnapshot,
) -> syn::Result<syn::Fields> {
    Ok(match fields {
        syn::Fields::Named(mut fields) => {
            let mut active = syn::punctuated::Punctuated::new();
            for mut field in fields.named {
                if configure_source_attributes(&mut field.attrs, cfg)? {
                    active.push(field);
                }
            }
            fields.named = active;
            syn::Fields::Named(fields)
        }
        syn::Fields::Unnamed(mut fields) => {
            let mut active = syn::punctuated::Punctuated::new();
            for mut field in fields.unnamed {
                if configure_source_attributes(&mut field.attrs, cfg)? {
                    active.push(field);
                }
            }
            fields.unnamed = active;
            syn::Fields::Unnamed(fields)
        }
        syn::Fields::Unit => syn::Fields::Unit,
    })
}

/// Borrows every declaration field in the resolver's canonical flattened order.
fn active_item_fields<'item>(item: &'item Item, cfg: &CargoCfgSnapshot) -> Vec<&'item syn::Field> {
    match item {
        Item::Struct(item) => item
            .fields
            .iter()
            .filter(|field| matches!(configured_attribute_metas(&field.attrs, cfg), Ok(Some(_))))
            .collect(),
        Item::Enum(item) => item
            .variants
            .iter()
            .filter(|variant| {
                matches!(configured_attribute_metas(&variant.attrs, cfg), Ok(Some(_)))
            })
            .flat_map(|variant| {
                variant.fields.iter().filter(|field| {
                    matches!(configured_attribute_metas(&field.attrs, cfg), Ok(Some(_)))
                })
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Counts fixed abstract container markers within one authored field type.
fn type_marker_ranges(ty: &Type) -> Vec<Range<u32>> {
    /// Collects exact authored ranges of declaration-only storage markers.
    struct Collector(Vec<Range<u32>>);
    impl<'ast> syn::visit::Visit<'ast> for Collector {
        fn visit_type(&mut self, ty: &'ast Type) {
            if let Type::Macro(node) = ty
                && node.mac.path.get_ident().is_some_and(|ident| {
                    matches!(
                        ident.to_string().as_str(),
                        "boxed" | "one_or_many" | "zero_or_many"
                    )
                })
            {
                self.0.push(span_range(node.span()));
                if let Ok(inner) = syn::parse2::<Type>(node.mac.tokens.clone()) {
                    self.visit_type(&inner);
                }
                return;
            }
            syn::visit::visit_type(self, ty);
        }
    }
    let mut collector = Collector(Vec::new());
    collector.visit_type(ty);
    collector.0
}

/// Applies declaration defaults, restrictions, and representation-specific containers.
fn prepare_item(item: &mut Item, facade: &str, arena_ast: bool) -> syn::Result<()> {
    let item_span = item.span();
    let facade_ident = syn::Ident::new(facade, item_span);
    validate_field_lifetimes(item)?;
    let (attrs, vis, generics) = match item {
        Item::Struct(item) => (&mut item.attrs, &mut item.vis, &mut item.generics),
        Item::Enum(item) => (&mut item.attrs, &mut item.vis, &mut item.generics),
        _ => unreachable!("declaration parser checked item kind"),
    };
    validate_generics(generics)?;
    if matches!(vis, Visibility::Inherited) {
        *vis = parse_quote_spanned!(item_span=> pub);
    }
    let derive: Attribute = syn::parse_quote_spanned!(item_span=> #[derive(#facade_ident::Node)]);
    attrs.push(derive);
    let mut lowerer = MarkerLowerer {
        facade,
        arena_ast,
        error: None,
    };
    lowerer.visit_item_mut(item);
    if let Some(error) = lowerer.error {
        return Err(error);
    }
    default_named_field_visibility(item);
    Ok(())
}

/// Rejects authored lifetimes in semantic fields without interpreting opaque bounds.
fn validate_field_lifetimes(item: &Item) -> syn::Result<()> {
    let mut finder = ExplicitLifetimeFinder::default();
    match item {
        Item::Struct(item) => {
            for field in &item.fields {
                finder.visit_type(&field.ty);
            }
        }
        Item::Enum(item) => {
            for variant in &item.variants {
                for field in &variant.fields {
                    finder.visit_type(&field.ty);
                }
            }
        }
        _ => {}
    }
    finder.first.map_or(Ok(()), |span| Err(syn::Error::new(span, "explicit lifetime arguments are not allowed in `ast_node!` declarations; generation supplies `'input`")))
}

/// Rejects declaration generic forms whose generated signature is ambiguous.
fn validate_generics(generics: &syn::Generics) -> syn::Result<()> {
    for parameter in &generics.params {
        match parameter {
            GenericParam::Lifetime(parameter) => {
                return Err(syn::Error::new(
                    parameter.span(),
                    "Node declarations cannot declare lifetime parameters; generation infers `'input`",
                ));
            }
            GenericParam::Const(parameter) => {
                return Err(syn::Error::new(
                    parameter.span(),
                    "const-generic Node declarations are not supported",
                ));
            }
            GenericParam::Type(parameter) if parameter.default.is_some() => {
                return Err(syn::Error::new(
                    parameter.span(),
                    "Node declaration type parameters cannot have defaults",
                ));
            }
            GenericParam::Type(_) => {}
        }
    }
    Ok(())
}

/// Gives named struct fields the declaration language's public default.
fn default_named_field_visibility(item: &mut Item) {
    let Item::Struct(item) = item else { return };
    for field in &mut item.fields {
        if matches!(field.vis, Visibility::Inherited) {
            field.vis = parse_quote_spanned!(field.span()=> pub);
        }
    }
}

/// Rewrites declaration-only type macros into the existing semantic container catalog.
struct MarkerLowerer<'a> {
    /// Configured facade used for arena and non-empty-vector paths.
    facade: &'a str,
    /// Whether generated nested storage uses arena-backed containers.
    arena_ast: bool,
    /// First marker syntax error, retained to avoid cascading diagnostics.
    error: Option<syn::Error>,
}

impl syn::visit_mut::VisitMut for MarkerLowerer<'_> {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if let Type::Macro(type_macro) = ty {
            let Some(name) = type_macro
                .mac
                .path
                .get_ident()
                .map(|ident| ident.unraw().to_string())
            else {
                self.error = Some(syn::Error::new(
                    type_macro.span(),
                    "declaration type markers must be unqualified `boxed!`, `one_or_many!`, or `zero_or_many!`",
                ));
                return;
            };
            if matches!(name.as_str(), "boxed" | "one_or_many" | "zero_or_many") {
                let Ok(mut inner) = syn::parse2::<Type>(type_macro.mac.tokens.clone()) else {
                    self.error = Some(syn::Error::new(
                        type_macro.span(),
                        format!("`{name}!` requires exactly one type"),
                    ));
                    return;
                };
                self.visit_type_mut(&mut inner);
                let span = type_macro.span();
                let facade = syn::Ident::new(self.facade, span);
                *ty = match (name.as_str(), self.arena_ast) {
                    ("boxed", false) => parse_quote_spanned!(span=> Box<#inner>),
                    ("boxed", true) => {
                        parse_quote_spanned!(span=> #facade::ArenaBox<'input, #inner>)
                    }
                    ("one_or_many", false) => parse_quote_spanned!(span=> #facade::Vec1<#inner>),
                    ("one_or_many", true) => {
                        parse_quote_spanned!(span=> #facade::ArenaVec1<'input, #inner>)
                    }
                    ("zero_or_many", false) => parse_quote_spanned!(span=> Vec<#inner>),
                    ("zero_or_many", true) => {
                        parse_quote_spanned!(span=> #facade::ArenaVec<'input, #inner>)
                    }
                    _ => unreachable!(),
                };
                return;
            }
            self.error = Some(syn::Error::new(
                type_macro.span(),
                "unsupported declaration type macro; only `boxed!`, `one_or_many!`, and `zero_or_many!` are accepted",
            ));
            return;
        }
        syn::visit_mut::visit_type_mut(self, ty);
    }
}

/// Finds forbidden explicit lifetimes in authored semantic type syntax.
#[derive(Default)]
struct ExplicitLifetimeFinder {
    /// First authored lifetime location.
    first: Option<Span>,
}

impl<'ast> syn::visit::Visit<'ast> for ExplicitLifetimeFinder {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        if self.first.is_none() {
            self.first = Some(lifetime.span());
        }
    }

    fn visit_type_macro(&mut self, node: &'ast syn::TypeMacro) {
        if self.first.is_none()
            && let Ok(inner) = syn::parse2::<Type>(node.mac.tokens.clone())
        {
            let mut nested = Self::default();
            nested.visit_type(&inner);
            self.first = nested.first;
        }
    }
}

/// Returns the declared identifier for a supported item.
fn item_name(item: &Item) -> Option<String> {
    match item {
        Item::Struct(item) => Some(item.ident.unraw().to_string()),
        Item::Enum(item) => Some(item.ident.unraw().to_string()),
        Item::Type(item) => Some(item.ident.unraw().to_string()),
        _ => None,
    }
}

/// Reads the authored `#[restricts(Base)]` body of one declaration, or `None` when the
/// declaration carries no such attribute.
///
/// Only the failures that make the attribute unreadable are reported here, as syntax errors:
/// a missing or malformed base path, and a generic declaration, which a grammar nonterminal
/// cannot be. Every authoring failure the model defines — a variant with fields, an unknown
/// variant name, a base that is not an enum Node, a base cycle — is recorded rather than
/// rejected, so that source-model lowering reports it at its own registered code with the base
/// resolved.
fn restriction_syntax(item: &Item) -> syn::Result<Option<DeclarationRestriction>> {
    let (attrs, ident, generics) = match item {
        Item::Struct(item) => (&item.attrs, &item.ident, &item.generics),
        Item::Enum(item) => (&item.attrs, &item.ident, &item.generics),
        _ => return Ok(None),
    };
    let Some(attribute) = attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("restricts"))
    else {
        return Ok(None);
    };
    let RestrictsArguments {
        base,
        leading_only,
        ungrouped,
    } = attribute.parse_args().map_err(|error| {
        syn::Error::new(
            error.span(),
            "#[restricts(Base)] names one base Node: the expression this Node restricts, \
                 with `leading` after it when only a leading operand is restricted, and \
                 `ungrouped` when the grouping of the base is refused",
        )
    })?;
    if !generics.params.is_empty() {
        return Err(syn::Error::new(
            generics.span(),
            "a restricted expression is a grammar nonterminal, not a type, and takes no generic parameters",
        ));
    }
    let variants = match item {
        Item::Enum(item) => item
            .variants
            .iter()
            .map(|variant| DeclarationRestrictedVariant {
                name: variant.ident.unraw().to_string(),
                range: span_range(variant.ident.span()),
                has_fields: !matches!(variant.fields, syn::Fields::Unit),
            })
            .collect(),
        _ => Vec::new(),
    };
    let configured = attrs
        .iter()
        .filter(|attribute| {
            !matches!(
                attribute
                    .path()
                    .get_ident()
                    .map(ToString::to_string)
                    .as_deref(),
                Some("restricts" | "doc" | "cfg" | "cfg_attr"),
            )
        })
        .map(|attribute| {
            (
                attribute
                    .path()
                    .get_ident()
                    .map_or_else(|| "?".to_owned(), ToString::to_string),
                span_range(attribute.span()),
            )
        })
        .collect();
    Ok(Some(DeclarationRestriction {
        range: span_range(ident.span()),
        base_range: span_range(base.span()),
        variants,
        enumerated: matches!(item, Item::Enum(_)),
        leading_only,
        ungrouped,
        configured,
    }))
}

/// The arguments of `#[restricts(Base)]`, with the options `leading` and `ungrouped` after it.
struct RestrictsArguments {
    /// The base Node the declaration restricts.
    base: syn::Path,
    /// Whether `leading` follows the base.
    leading_only: bool,
    /// Whether `ungrouped` follows the base.
    ungrouped: bool,
}

impl syn::parse::Parse for RestrictsArguments {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let base = input.parse()?;
        let mut leading_only = false;
        let mut ungrouped = false;
        while input.parse::<Option<syn::Token![,]>>()?.is_some() && !input.is_empty() {
            let option: syn::Ident = input.parse()?;
            let selected = if option == "leading" {
                &mut leading_only
            } else if option == "ungrouped" {
                &mut ungrouped
            } else {
                return Err(syn::Error::new(
                    option.span(),
                    "the options of #[restricts(Base, ...)] are `leading` and `ungrouped`",
                ));
            };
            if std::mem::replace(selected, true) {
                return Err(syn::Error::new(option.span(), "duplicate option"));
            }
        }
        Ok(Self {
            base,
            leading_only,
            ungrouped,
        })
    }
}

/// Expands one restricted expression to the type alias that stands for it: a restricted Node is
/// not an AST type, so every use of its name in field position is a use of its base's type, and
/// the alias is what makes the resolver see exactly that. The alias is never emitted into the
/// generated crate; it exists so that the name resolves and so that the site that names it can
/// carry the restriction into LR lowering.
fn restriction_alias(item: &Item) -> syn::Result<Item> {
    let (attrs, ident) = match item {
        Item::Struct(item) => (&item.attrs, &item.ident),
        Item::Enum(item) => (&item.attrs, &item.ident),
        _ => unreachable!("a restricted declaration is a struct or an enum"),
    };
    let RestrictsArguments { base, .. } = attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("restricts"))
        .expect("the caller read the restriction off this declaration first")
        .parse_args()?;
    let ident = ident.clone();
    Ok(syn::parse_quote_spanned!(item.span()=> pub type #ident = #base;))
}

#[cfg(test)]
mod tests {
    use quote::ToTokens as _;

    use super::expand_declarations;
    use crate::source_syntax::CargoCfgSnapshot;

    /// Parses source items for isolated declaration expansion tests.
    fn items(source: &str) -> Vec<syn::Item> {
        syn::parse_file(source).unwrap().items
    }

    #[test]
    fn qualified_declarations_lower_markers_and_apply_public_defaults() {
        let expansion = expand_declarations(
            &items("recursa::ast_node! { struct Root { values: one_or_many!(boxed!(Leaf)) } }"),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty());
        assert_eq!(
            expansion.origins[0].1.field_marker_ranges,
            vec![vec![43..69, 56..68]]
        );
        let rendered = expansion.items[0].to_token_stream().to_string();
        assert!(rendered.contains("pub struct Root"));
        assert!(rendered.contains("pub values : recursa :: Vec1 < Box < Leaf > >"));
        let emitted = expansion.origins[0]
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(!emitted.contains("recursa :: Node"));
    }

    #[test]
    fn a_refused_form_is_analyzed_as_a_refused_variant_and_never_emitted() {
        let expand = |source: &str| {
            expand_declarations(
                &items(&format!("recursa::ast_node! {{ {source} }}")),
                "recursa",
                false,
                &CargoCfgSnapshot::default(),
            )
        };
        let expansion = expand(
            "#[group(prefix(OPEN), suffix(CLOSE))]
             #[refused(syntax(Long, #[prefix(AND)] Short), message = \"too long\", cite = \"a\", at = 1)]
             #[refused(syntax(boxed!(Self)), parse(prec = LOW), message = \"no\", cite = \"b\")]
             enum Expr { Name(Name) }",
        );
        assert!(expansion.errors.is_empty(), "{:?}", expansion.errors);
        let syn::Item::Enum(analyzed) = &expansion.items[0] else {
            panic!("an enum stays an enum");
        };
        let names = analyzed
            .variants
            .iter()
            .map(|variant| variant.ident.to_string())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "Name",
                "__RecursaRefused0",
                "__RecursaRefused1",
                super::GROUPING_VARIANT
            ]
        );
        let analyzed = analyzed.to_token_stream().to_string();
        for expected in [
            "reject (variant (__RecursaRefused0) , message = \"too long\" , cite = \"a\" , at = 1)",
            "# [parse (prec = LOW)] __RecursaRefused1",
        ] {
            assert!(analyzed.contains(expected), "{expected}: {analyzed}");
        }
        let emitted = expansion.origins[0]
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(!emitted.contains("__Recursa"), "{emitted}");
        assert!(
            emitted.contains(
                "Rejection rules: a form with no variant (too long); a form with no variant (no)."
            ),
            "{emitted}"
        );

        for (source, message) in [
            (
                "#[refused(syntax(B), message = \"m\", cite = \"c\")] struct A;",
                "an enum Node",
            ),
            (
                "#[refused(syntax(B), message = \"m\", cite = \"c\")] #[restricts(Base)] enum A { B }",
                "an enum Node",
            ),
            (
                "#[refused(message = \"m\", cite = \"c\")] enum A { B }",
                "needs `syntax(...)`",
            ),
            (
                "#[refused(syntax(), message = \"m\", cite = \"c\")] enum A { B }",
                "needs `syntax(...)`",
            ),
            (
                "#[refused(syntax(B), syntax(C), message = \"m\", cite = \"c\")] enum A { B }",
                "one `syntax(...)`",
            ),
            (
                "#[refused(syntax(B), variant(B), message = \"m\", cite = \"c\")] enum A { B }",
                "one `syntax(...)`",
            ),
            (
                "#[refused(syntax(B), cite = \"c\")] enum A { B }",
                "refused requires a `message` entry",
            ),
            (
                "#[refused(syntax(B), message = \"m\")] enum A { B }",
                "refused requires a `cite` entry",
            ),
            (
                "#[refused(syntax(B), message = \"m\", cite = \"c\", at = first)] enum A { B }",
                "`at = 1`",
            ),
        ] {
            let errors = expand(source).errors;
            assert_eq!(errors.len(), 1, "{source}");
            assert!(
                errors[0].to_string().contains(message),
                "{source}: {}",
                errors[0]
            );
        }
    }

    #[test]
    fn a_grouping_is_analyzed_as_the_last_variant_and_never_emitted() {
        let expand = |source: &str| {
            expand_declarations(
                &items(source),
                "recursa",
                false,
                &CargoCfgSnapshot::default(),
            )
        };
        let expansion = expand(
            "recursa::ast_node! { #[group(prefix(OPEN), suffix(CLOSE))] enum Expr { Name(Name), } }",
        );
        assert!(expansion.errors.is_empty());
        let syn::Item::Enum(analyzed) = &expansion.items[0] else {
            panic!("an enum stays an enum");
        };
        assert_eq!(analyzed.variants.len(), 2);
        assert_eq!(analyzed.variants[1].ident, super::GROUPING_VARIANT);
        for (option, name) in [
            ("redundant = drop", super::GROUPING_VARIANT),
            ("redundant = keep", super::KEPT_GROUPING_VARIANT),
            ("redundant = keep,", super::KEPT_GROUPING_VARIANT),
        ] {
            let expansion = expand(&format!(
                "recursa::ast_node! {{ #[group(prefix(OPEN), suffix(CLOSE), {option})] enum A {{ B }} }}"
            ));
            assert!(expansion.errors.is_empty(), "{option}");
            let syn::Item::Enum(analyzed) = &expansion.items[0] else {
                panic!("an enum stays an enum");
            };
            assert_eq!(analyzed.variants[1].ident, name, "{option}");
            let emitted = &expansion.origins[0].1.concrete_item;
            let emitted = emitted.to_token_stream().to_string();
            assert!(!emitted.contains(name), "{emitted}");
        }
        let emitted = expansion.origins[0]
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(emitted.contains("Name (Name)"), "{emitted}");
        assert!(!emitted.contains("group"), "{emitted}");
        assert!(!emitted.contains(super::GROUPING_VARIANT), "{emitted}");

        for (source, message) in [
            (
                "#[group(prefix(OPEN), suffix(CLOSE))] struct A;",
                "an enum Node",
            ),
            (
                "#[group(OPEN, this, CLOSE)] enum A { B }",
                "write #[group(prefix(OPEN), suffix(CLOSE))]",
            ),
            (
                "#[group(prefix(OPEN))] enum A { B }",
                "a token on each side",
            ),
            (
                "#[group(prefix(OPEN OPEN), suffix(CLOSE))] enum A { B }",
                "names one fixed token",
            ),
            (
                "#[group(prefix(OPEN), prefix(OPEN), suffix(CLOSE))] enum A { B }",
                "`prefix` once",
            ),
            (
                "#[group(prefix(OPEN), suffix(CLOSE), redundant = maybe)] enum A { B }",
                "`redundant = keep`",
            ),
            (
                "#[group(prefix(OPEN), suffix(CLOSE), redundant = keep, redundant = drop)] enum A { B }",
                "`redundant` once",
            ),
            (
                "#[group(prefix(OPEN), suffix(CLOSE), keep)] enum A { B }",
                "`redundant = keep`",
            ),
            (
                "#[group(prefix(A), suffix(B))] #[group(prefix(C), suffix(D))] enum A { B }",
                "at most one",
            ),
        ] {
            let errors = expand(&format!("recursa::ast_node! {{ {source} }}")).errors;
            assert_eq!(errors.len(), 1, "{source}");
            assert!(errors[0].to_string().contains(message), "{}", errors[0]);
        }
    }

    #[test]
    fn imported_and_renamed_outer_macros_are_discovered_but_unrelated_bare_macros_are_not() {
        let expansion = expand_declarations(
            &items(
                "use recursa::ast_node as declare; declare! { enum Root { Unit } } ast_node! { nonsense }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty());
        assert_eq!(expansion.origins.len(), 1);
        assert!(matches!(expansion.items[2], syn::Item::Macro(_)));
    }

    #[test]
    fn facade_glob_import_discovers_ast_node_unless_a_local_macro_shadows_it() {
        let imported = expand_declarations(
            &items("use recursa::*; ast_node! { struct Root; }"),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert_eq!(imported.origins.len(), 1);

        let shadowed = expand_declarations(
            &items(
                "use recursa::*; macro_rules! ast_node { ($($t:tt)*) => {} } ast_node! { unrelated }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(shadowed.origins.is_empty());
        assert!(shadowed.errors.is_empty());
    }

    #[test]
    fn inactive_local_macro_does_not_shadow_an_imported_declaration_macro() {
        let expansion = expand_declarations(
            &items(
                "use recursa::ast_node; #[cfg(any())] macro_rules! ast_node { ($($t:tt)*) => {} } ast_node! { struct Root; }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty());
        assert_eq!(
            expansion
                .origins
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["Root"]
        );
    }

    #[test]
    fn classifications_and_text_rules_are_stripped_and_documented() {
        let expansion = expand_declarations(
            &items(
                r#"recursa::ast_node! {
                    #[classify(Named.name, fold = crate::fold, text("path", Path))]
                    #[reject(once(Path), message = "only one PATH", cite = "gram.y 14047")]
                    #[reject(not_in(Named, "path"), message = "unrecognized", cite = "gram.y 14065")]
                    pub enum Opt {
                        Path(Value),
                        Named(NamedOption),
                    }
                }"#,
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty(), "{:?}", expansion.errors);
        let emitted = expansion
            .origins
            .iter()
            .find(|(name, _)| name == "Opt")
            .expect("the declaration is expanded")
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(
            !emitted.contains("classify") && !emitted.contains("not_in"),
            "the emitted type carries no grammar-owned attribute: {emitted}"
        );
        assert!(
            emitted.contains(
                "Rejection rules: more than one of `Path` (only one PATH); `Named` named other \
                 than `path` (unrecognized). Classification: `Named` named `path` counts as \
                 `Path`."
            ),
            "the emitted type documents every rule and classification: {emitted}"
        );
    }

    #[test]
    fn a_refused_variant_and_a_validation_hook_never_reach_the_emitted_type() {
        let expansion = expand_declarations(
            &items(
                r#"recursa::ast_node! {
                    #[reject(
                        variant(Last),
                        code = "42P20",
                        message = "frame start cannot be LAST",
                        cite = "gram.y 16335",
                    )]
                    #[validate(crate::check)]
                    pub enum Bound {
                        First,
                        Last,
                        #[validate(crate::check_many)]
                        Many(Name),
                    }
                }"#,
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty(), "{:?}", expansion.errors);
        let emitted = expansion
            .origins
            .iter()
            .find(|(name, _)| name == "Bound")
            .expect("the declaration is expanded")
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(
            !emitted.contains("reject") && !emitted.contains("validate"),
            "the emitted type carries no grammar-owned attribute: {emitted}"
        );
        assert!(
            emitted.contains("Rejection rules: `Last` (frame start cannot be LAST)."),
            "the emitted type documents the refused variant: {emitted}"
        );
    }

    #[test]
    fn rejection_rules_are_stripped_from_the_emitted_type_and_documented_on_it() {
        let expansion = expand_declarations(
            &items(
                r#"recursa::ast_node! {
                    #[reject(
                        pair(NotDeferrable, InitiallyDeferred),
                        message = "constraint declared INITIALLY DEFERRED must be DEFERRABLE",
                        cite = "gram.y 6114",
                    )]
                    #[reject(
                        pair(NotDeferrable, Deferrable),
                        pair(InitiallyImmediate, InitiallyDeferred),
                        message = "conflicting constraint properties",
                        cite = "gram.y 6121",
                    )]
                    pub enum Attr {
                        NotDeferrable,
                        Deferrable,
                        InitiallyImmediate,
                        InitiallyDeferred,
                    }
                }"#,
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty(), "{:?}", expansion.errors);
        let emitted = expansion
            .origins
            .iter()
            .find(|(name, _)| name == "Attr")
            .expect("the declaration is expanded")
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        // The attribute is grammar-owned, so rustc never sees it; one generated documentation
        // line states the rules instead (`docs/declared-rejections.md`).
        assert!(
            !emitted.contains("reject"),
            "the emitted type carries no grammar-owned attribute: {emitted}"
        );
        assert!(
            emitted.contains(
                "Rejection rules: `NotDeferrable` with `InitiallyDeferred` \
                 (constraint declared INITIALLY DEFERRED must be DEFERRABLE); \
                 `NotDeferrable` with `Deferrable`, `InitiallyImmediate` with \
                 `InitiallyDeferred` (conflicting constraint properties)."
            ),
            "the emitted type documents every rule and its message: {emitted}"
        );
    }

    #[test]
    fn local_macro_shadows_only_later_bare_invocations() {
        let expansion = expand_declarations(
            &items(
                "use recursa::ast_node; ast_node! { struct Before; } macro_rules! ast_node { ($($t:tt)*) => {} } ast_node! { unrelated tokens }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty());
        assert_eq!(
            expansion
                .origins
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            ["Before"]
        );
        assert!(matches!(expansion.items.last(), Some(syn::Item::Macro(_))));
    }

    #[test]
    fn inactive_declarations_do_not_parse_their_invalid_body() {
        let expansion = expand_declarations(
            &items("#[cfg(windows)] recursa::ast_node! { invalid declaration tokens }"),
            "recursa",
            false,
            &CargoCfgSnapshot::default().with_flag("unix"),
        );
        assert!(expansion.errors.is_empty());
        assert!(expansion.origins.is_empty());
    }

    #[test]
    fn inactive_inner_items_and_fields_are_skipped_before_declaration_validation() {
        let expansion = expand_declarations(
            &items(
                "recursa::ast_node! { #[cfg(any())] struct Ignored<'a> { bad: &'a str } struct Root { #[cfg(any())] bad: unsupported!(Leaf) } }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty(), "{:?}", expansion.errors);
        assert_eq!(expansion.origins.len(), 1);
        let emitted = expansion.origins[0]
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(emitted.contains("struct Root"));
        assert!(!emitted.contains("bad"));
    }

    #[test]
    fn emitted_items_select_cfg_attr_and_remove_nested_grammar_attributes() {
        let expansion = expand_declarations(
            &items(
                "recursa::ast_node! { #[cfg_attr(unix, derive(Clone))] struct Root { #[cfg_attr(unix, prefix(always(OPEN)))] active: Leaf, #[cfg(windows)] inactive: Leaf } }",
            ),
            "recursa",
            false,
            &CargoCfgSnapshot::default().with_flag("unix"),
        );
        assert!(expansion.errors.is_empty());
        let emitted = expansion.origins[0]
            .1
            .concrete_item
            .to_token_stream()
            .to_string();
        assert!(emitted.contains("derive (Clone)"), "{emitted}");
        assert!(emitted.contains("active : Leaf"), "{emitted}");
        assert!(!emitted.contains("prefix"), "{emitted}");
        assert!(!emitted.contains("inactive"), "{emitted}");
    }

    #[test]
    fn arena_markers_lower_to_arena_containers_with_the_generated_lifetime() {
        let expansion = expand_declarations(
            &items(
                "recursa::ast_node! { pub(crate) struct Root { pub(super) values: zero_or_many!(Leaf) } }",
            ),
            "recursa",
            true,
            &CargoCfgSnapshot::default(),
        );
        assert!(expansion.errors.is_empty());
        let rendered = expansion.items[0].to_token_stream().to_string();
        assert!(rendered.contains("pub (crate) struct Root"));
        assert!(rendered.contains("pub (super) values : recursa :: ArenaVec < 'input , Leaf >"));
    }

    #[test]
    fn explicit_lifetimes_and_unsupported_generic_forms_are_rejected() {
        for source in [
            "recursa::ast_node! { struct Root<'a> { value: Leaf } }",
            "recursa::ast_node! { struct Root<T = Leaf> { value: T } }",
            "recursa::ast_node! { struct Root<const N: usize> { value: Leaf } }",
            "recursa::ast_node! { struct Root { value: Leaf<'input> } }",
        ] {
            let expansion = expand_declarations(
                &items(source),
                "recursa",
                false,
                &CargoCfgSnapshot::default(),
            );
            assert_eq!(expansion.errors.len(), 1, "{source}");
        }
    }
}
