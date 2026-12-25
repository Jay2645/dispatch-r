//! Checks the name of the shop in each language.

use dioxus::prelude::*;
use dispatchrr_inventory_screens::{SHOP, TEXT_FILES};
use dispatchrr_web_shell::words::Words;

#[test]
fn the_shop_has_a_name_in_each_language() {
    for (language, name) in [("en-US", "Shop"), ("en-GB", "Workshop")] {
        let words = Words::new(TEXT_FILES, &[language.to_owned()]).unwrap();
        let page = VirtualDom::new(|| rsx! {}).with_root_context(words);
        let label = page.in_scope(ScopeId::ROOT, SHOP.label).unwrap();
        assert_eq!(label, name);
    }
}
