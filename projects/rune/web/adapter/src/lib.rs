//! Bounded consumer of existing RUNE metadata contracts; no runtime authority.
use serde_json::{Value, json};

pub use rune_adapters::replay::MAX_REQUEST;

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub fn replay(text: &str) -> String {
    rune_adapters::replay::replay(text)
}

pub fn examples() -> String {
    let entity = json!({"id":"sample.entity","version":"v0","kind":"entity","rust_type":"SampleEntity","fields":[{"name":"count","rust_type":"u64","metadata":{"required":true,"min":"0","max":"18446744073709551615"}}],"invariants":[],"trace_links":[{"relation":"requirement","target":"SAMPLE-01"}],"extensions":[]});
    let mut annotated = entity.clone();
    annotated["invariants"] = json!([{"id":"SAMPLE-INV-01","text":"Count is retained metadata; this text is not executed."}]);
    let collection = json!({"collection_id":"sample.collection","collection_version":"v0","descriptors":[entity.clone(),json!({"id":"sample.event","version":"v0","kind":"event","rust_type":"SampleEvent","fields":[],"invariants":[],"trace_links":[],"extensions":[]})]});
    let mut with_invariant = collection.clone();
    with_invariant["descriptors"][0] = annotated.clone();
    let mut unknown = entity.clone();
    unknown["unrecognized"] = json!({"exact_integer":18446744073709551615_u64});
    let mut examples = serde_json::Map::new();
    for (name, kind, profile, input) in [
        (
            "descriptor",
            "descriptor",
            "rune.neutral_descriptor_json",
            entity.clone(),
        ),
        (
            "documentation",
            "descriptor",
            "rune.documentation_packet_json",
            annotated,
        ),
        (
            "data-contract",
            "descriptor",
            "rune.data_contract_json",
            entity,
        ),
        (
            "collection",
            "collection",
            "rune.neutral_descriptor_json",
            collection,
        ),
        (
            "adapter-limit",
            "collection",
            "rune.documentation_packet_json",
            with_invariant,
        ),
        (
            "unknown-fields",
            "descriptor",
            "rune.neutral_descriptor_json",
            unknown,
        ),
    ] {
        examples.insert(
            name.into(),
            json!({"kind":kind,"profile":profile,"input_json":serde_json::to_string_pretty(&input).unwrap()}),
        );
    }
    Value::Object(examples).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example(name: &str) -> Value {
        serde_json::from_str::<Value>(&examples()).unwrap()[name].clone()
    }
    fn result(req: Value) -> Value {
        serde_json::from_str(&replay(&req.to_string())).unwrap()
    }
    #[test]
    fn all_examples_generate() {
        for (_, req) in serde_json::from_str::<Value>(&examples())
            .unwrap()
            .as_object()
            .unwrap()
        {
            assert_eq!(result(req.clone())["ok"], true);
        }
    }
    #[test]
    fn adapter_fails_without_discarding_profile_output() {
        let r = result(example("adapter-limit"));
        assert_eq!(r["review"]["status"], "unsupported");
        assert!(
            r["artifact_json"]
                .as_str()
                .unwrap()
                .contains("sample.collection")
        );
    }
    #[test]
    fn exact_input_and_unknown_disclosure() {
        let mut req = example("unknown-fields");
        let raw = req["input_json"].as_str().unwrap().replace('\n', "\r\n");
        req["input_json"] = json!(raw);
        let r = result(req);
        assert_eq!(r["input_json"], raw);
        assert_eq!(r["ignored_fields"], json!(["unrecognized"]));
        assert!(
            r["input_json"]
                .as_str()
                .unwrap()
                .contains("18446744073709551615")
        );
    }
    #[test]
    fn collection_member_identity_checked() {
        let mut req = example("collection");
        let mut c: Value = serde_json::from_str(req["input_json"].as_str().unwrap()).unwrap();
        c["descriptors"][0]["id"] = json!("");
        req["input_json"] = json!(c.to_string());
        assert_eq!(result(req)["ok"], false);
    }
    #[test]
    fn unsupported_version_fails() {
        let mut req = example("descriptor");
        req["input_json"] = json!(req["input_json"].as_str().unwrap().replace("v0", "v99"));
        assert!(
            result(req)["diagnostic"]["message"]
                .as_str()
                .unwrap()
                .contains("PROFILE-VERSION")
        );
    }
    #[test]
    fn duplicate_known_keys_fail() {
        let mut req = example("descriptor");
        req["input_json"] = json!("{\"id\":\"a\",\"id\":\"b\"}");
        assert_eq!(result(req)["ok"], false);
    }
    #[test]
    fn limits_and_bad_json_fail() {
        assert!(replay(&" ".repeat(MAX_REQUEST + 1)).contains("LIMIT"));
        assert!(replay("{broken").contains("REQUEST"));
    }
}
