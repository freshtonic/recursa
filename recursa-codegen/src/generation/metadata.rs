//! Authored metadata that Recursa carries to tools and never interprets.

use super::*;

/// The `#[meta(...)]` entries of each Node that declares some, by key.
pub(super) type NodeMetadata = BTreeMap<NodeId, BTreeMap<String, String>>;

/// Plans the metadata of every Node, and refuses `#[meta(...)]` at any other place.
pub(super) fn plan_metadata(resolved: &ResolvedSourceGrammar) -> Result<NodeMetadata, String> {
    let mut plan = NodeMetadata::new();
    for node in &resolved.nodes {
        let entries = metadata_entries(&node.metas, &node.ident)?;
        if !entries.is_empty() {
            plan.insert(node.id, entries);
        }
        let variants = match &node.body {
            ResolvedNodeBody::Enum { variants } => variants.as_slice(),
            _ => &[],
        };
        let misplaced = variants
            .iter()
            .map(|variant| &variant.metas)
            .chain(node.fields.iter().map(|field| &field.metas))
            .flatten()
            .any(|meta| meta.path().is_ident("meta"));
        if misplaced {
            return Err(format!(
                "`#[meta(...)]` in `{}` is on a variant or a field; put it on the type",
                node.ident
            ));
        }
    }
    Ok(plan)
}

/// Reads the `meta(key = "value", ...)` declarations of one Node.
fn metadata_entries(
    metas: &[syn::Meta],
    subject: &str,
) -> Result<BTreeMap<String, String>, String> {
    let mut entries = BTreeMap::new();
    for meta in metas.iter().filter(|meta| meta.path().is_ident("meta")) {
        let malformed = || {
            format!(
                "`#[meta(...)]` on `{subject}` takes `key = \"value\"` entries with string values"
            )
        };
        let assignments = meta
            .require_list()
            .and_then(|list| {
                list.parse_args_with(
                    syn::punctuated::Punctuated::<syn::MetaNameValue, syn::Token![,]>::parse_terminated,
                )
            })
            .map_err(|_| malformed())?;
        for assignment in assignments {
            let (
                Some(key),
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(value),
                    ..
                }),
            ) = (assignment.path.get_ident(), &assignment.value)
            else {
                return Err(malformed());
            };
            let key = key.unraw().to_string();
            if entries.insert(key.clone(), value.value()).is_some() {
                return Err(format!("`#[meta(...)]` on `{subject}` repeats `{key}`"));
            }
        }
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads the metadata of one attribute list.
    fn entries(attributes: &[syn::Attribute]) -> Result<BTreeMap<String, String>, String> {
        let metas = attributes
            .iter()
            .map(|attribute| attribute.meta.clone())
            .collect::<Vec<_>>();
        metadata_entries(&metas, "Select")
    }

    #[test]
    fn entries_of_several_attributes_join_under_their_keys() {
        let entries = entries(&[
            syn::parse_quote!(#[meta(name = "Select statement", since = "9.1")]),
            syn::parse_quote!(#[derive(Debug)]),
            syn::parse_quote!(#[meta(description = "Reads rows.")]),
        ])
        .expect("well-formed metadata");
        assert_eq!(
            entries.into_iter().collect::<Vec<_>>(),
            [
                ("description".to_owned(), "Reads rows.".to_owned()),
                ("name".to_owned(), "Select statement".to_owned()),
                ("since".to_owned(), "9.1".to_owned()),
            ]
        );
    }

    #[test]
    fn malformed_and_repeated_entries_are_refused() {
        for attribute in [
            syn::parse_quote!(#[meta]),
            syn::parse_quote!(#[meta("Select")]),
            syn::parse_quote!(#[meta(name = 1)]),
            syn::parse_quote!(#[meta(a::b = "c")]),
        ] {
            let error = entries(&[attribute]).expect_err("malformed metadata");
            assert!(error.contains("string values"), "{error}");
        }
        let error = entries(&[
            syn::parse_quote!(#[meta(name = "A")]),
            syn::parse_quote!(#[meta(name = "B")]),
        ])
        .expect_err("a repeated key");
        assert!(error.contains("repeats `name`"), "{error}");
    }
}
