//! Support for parsing and merging "impl shards".
//!
//! The parser accepts a gated "single associated item" impl form:
//!
//! ```ignore (illustrative)
//! impl Trait for Type fn method(...) { ... }
//! ```
//!
//! This module merges such shard impls (and only within the same module) into a single
//! `impl Trait for Type { ... }` before name resolution and lowering.

use rustc_ast as ast;
use rustc_ast::attr;
use rustc_ast::ptr::P;
use rustc_ast_pretty::pprust;
use rustc_data_structures::fx::FxHashMap;
use rustc_span::sym;
use thin_vec::ThinVec;

pub fn merge_impl_shards(krate: &mut ast::Crate) {
    merge_in_items(&mut krate.items);
}

fn merge_in_items(items: &mut ThinVec<P<ast::Item>>) {
    // Recurse first so each module is handled independently.
    for item in items.iter_mut() {
        recurse_into_modules(item);
    }

    let old_items = std::mem::take(items);
    let mut new_items: ThinVec<P<ast::Item>> = ThinVec::new();
    let mut first_impl_for_key: FxHashMap<String, usize> = FxHashMap::default();

    for item in old_items {
        let Some(key) = shard_key(&item) else {
            new_items.push(item);
            continue;
        };

        if let Some(&idx) = first_impl_for_key.get(&key) {
            // Merge this shard's items into the first impl with the same header.
            let shard_items = extract_impl_items(item);
            if let ast::ItemKind::Impl(impl_box) = &mut new_items[idx].kind {
                impl_box.items.extend(shard_items.into_iter());
            }
        } else {
            first_impl_for_key.insert(key, new_items.len());
            new_items.push(item);
        }
    }

    *items = new_items;
}

fn recurse_into_modules(item: &mut P<ast::Item>) {
    if let ast::ItemKind::Mod(_, _, ast::ModKind::Loaded(items, _, _, _)) = &mut item.kind {
        merge_in_items(items);
    }
}

fn shard_key(item: &ast::Item) -> Option<String> {
    if !attr::contains_name(&item.attrs, sym::rustc_impl_shard) {
        return None;
    }
    let ast::ItemKind::Impl(impl_box) = &item.kind else {
        return None;
    };
    let imp = &**impl_box;
    let trait_ref = imp.of_trait.as_ref()?;

    Some(impl_header_key(imp, trait_ref))
}

fn impl_header_key(imp: &ast::Impl, trait_ref: &ast::TraitRef) -> String {
    let mut s = String::new();

    // Header modifiers.
    if let ast::Safety::Unsafe(_) = imp.safety {
        s.push_str("unsafe ");
    }
    if let ast::Defaultness::Default(_) = imp.defaultness {
        s.push_str("default ");
    }
    if let ast::Const::Yes(_) = imp.constness {
        s.push_str("const ");
    }
    if let ast::ImplPolarity::Negative(_) = imp.polarity {
        s.push('!');
    }

    // Trait + self type.
    s.push_str(&pprust::path_to_string(&trait_ref.path));
    s.push_str(" for ");
    s.push_str(&pprust::ty_to_string(&imp.self_ty));

    // Generics + where-clause.
    s.push_str(&generics_key(&imp.generics));
    s
}

fn extract_impl_items(item: P<ast::Item>) -> ThinVec<P<ast::AssocItem>> {
    let ast::Item { kind, .. } = *item;
    let ast::ItemKind::Impl(impl_box) = kind else {
        return ThinVec::new();
    };
    impl_box.items
}

fn generics_key(generics: &ast::Generics) -> String {
    let mut out = String::new();

    if !generics.params.is_empty() {
        out.push('<');
        for (i, p) in generics.params.iter().enumerate() {
            if i != 0 {
                out.push_str(", ");
            }
            out.push_str(&generic_param_key(p));
        }
        out.push('>');
    }

    if generics.where_clause.has_where_token || !generics.where_clause.predicates.is_empty() {
        out.push_str(" where ");
        for (i, pred) in generics.where_clause.predicates.iter().enumerate() {
            if i != 0 {
                out.push_str(", ");
            }
            out.push_str(&where_predicate_key(pred));
        }
    }

    out
}

fn generic_param_key(param: &ast::GenericParam) -> String {
    let mut s = String::new();
    match &param.kind {
        ast::GenericParamKind::Lifetime => {
            s.push_str(&param.ident.to_string());
            if !param.bounds.is_empty() {
                // `bounds_to_string` prints trait bounds; lifetime bounds are also representable.
                s.push_str(": ");
                s.push_str(&pprust::bounds_to_string(&param.bounds));
            }
        }
        ast::GenericParamKind::Type { default } => {
            s.push_str(&param.ident.to_string());
            if !param.bounds.is_empty() {
                s.push_str(": ");
                s.push_str(&pprust::bounds_to_string(&param.bounds));
            }
            if let Some(ty) = default {
                s.push_str(" = ");
                s.push_str(&pprust::ty_to_string(ty));
            }
        }
        ast::GenericParamKind::Const { ty, default, .. } => {
            s.push_str("const ");
            s.push_str(&param.ident.to_string());
            s.push_str(": ");
            s.push_str(&pprust::ty_to_string(ty));
            if !param.bounds.is_empty() {
                s.push_str(": ");
                s.push_str(&pprust::bounds_to_string(&param.bounds));
            }
            if let Some(default) = default {
                s.push_str(" = ");
                s.push_str(&pprust::expr_to_string(&default.value));
            }
        }
    }
    s
}

fn where_predicate_key(pred: &ast::WherePredicate) -> String {
    match &pred.kind {
        ast::WherePredicateKind::BoundPredicate(p) => pprust::where_bound_predicate_to_string(p),
        ast::WherePredicateKind::EqPredicate(p) => format!(
            "{} = {}",
            pprust::ty_to_string(&p.lhs_ty),
            pprust::ty_to_string(&p.rhs_ty)
        ),
        ast::WherePredicateKind::RegionPredicate(p) => {
            // Good-enough structural key: use pretty printing for lifetime and bounds.
            let mut s = p.lifetime.ident.to_string();
            s.push_str(": ");
            // Lifetime bounds are encoded as `GenericBounds` in the AST.
            s.push_str(&pprust::bounds_to_string(&p.bounds));
            s
        }
    }
}

