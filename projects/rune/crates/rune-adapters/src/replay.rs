//! Bounded metadata replay shared by browser and command adapters.
use crate::{AdapterCatalog, AdapterCompatibilityCodes, ReviewPacketDocument};
use rune_core::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const MAX_REQUEST: usize = 262_144;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    kind: String,
    profile: String,
    input_json: String,
}

fn parse<T: for<'a> Deserialize<'a>>(text: &str) -> Result<(T, Vec<String>), String> {
    let mut ignored = Vec::new();
    let mut de = serde_json::Deserializer::from_str(text);
    let doc = serde_ignored::deserialize(&mut de, |path| ignored.push(path.to_string()))
        .map_err(|e| format!("RUNE-WEB-JSON {e}"))?;
    de.end().map_err(|e| format!("RUNE-WEB-JSON {e}"))?;
    Ok((doc, ignored))
}

fn encode(doc: &impl Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(doc).map_err(|e| format!("RUNE-WEB-SERIALIZE {e}"))
}

fn validate_descriptor(draft: DescriptorDraft) -> Result<DescriptorDocument, String> {
    draft.validate_with_codes("RUNE-WEB-ID", "RUNE-WEB-VERSION", "RUNE-WEB-KIND")
}

fn profile_check(profile: &ProfileDescriptor, doc: &DescriptorDocument) -> Result<(), String> {
    profile.validate_descriptor_with_codes(
        doc,
        ProfileCompatibilityCodes {
            unsupported_version: "RUNE-WEB-PROFILE-VERSION",
            unsupported_kind: "RUNE-WEB-PROFILE-KIND",
            unsupported_invariant: "RUNE-WEB-PROFILE-INVARIANT",
            unsupported_trace_link: "RUNE-WEB-PROFILE-TRACE",
            unsupported_extension: "RUNE-WEB-PROFILE-EXTENSION",
        },
    )
}

fn work(text: &str) -> Result<Value, String> {
    if text.len() > MAX_REQUEST {
        return Err("RUNE-WEB-LIMIT request exceeds 256 KiB UTF-8".into());
    }
    let req: Request = serde_json::from_str(text).map_err(|e| format!("RUNE-WEB-REQUEST {e}"))?;
    if req.input_json.len() > 131_072 {
        return Err("RUNE-WEB-LIMIT input exceeds 128 KiB UTF-8".into());
    }
    let catalog = ProfileCatalog::approved();
    let profile = catalog
        .find(&req.profile)
        .ok_or("RUNE-WEB-PROFILE unknown approved profile")?;
    let (normalized, ignored, check, artifact, inventory, review) = match req.kind.as_str() {
        "descriptor" => {
            let (draft, ignored) = parse::<DescriptorDraft>(&req.input_json)?;
            let doc = validate_descriptor(draft)?;
            profile_check(profile, &doc)?;
            let artifact = match profile.profile_id.as_str() {
                "rune.documentation_packet_json" => encode(
                    &DocumentationPacketDocument::from_descriptor(profile, doc.clone()),
                )?,
                "rune.data_contract_json" => {
                    encode(&DataContractDocument::from_descriptor(profile, doc.clone()))?
                }
                _ => encode(&GeneratedArtifactDocument {
                    profile_id: profile.profile_id.clone(),
                    profile_version: profile.profile_version.clone(),
                    output_artifact_kind: profile.output_artifact_kind.clone(),
                    descriptor: doc.clone(),
                })?,
            };
            (
                encode(&doc)?,
                ignored,
                encode(&CheckReportDocument::compatible(profile, &doc))?,
                artifact,
                None,
                json!({"status":"not-applicable","message":"Review adapter accepts collections only."}),
            )
        }
        "collection" => {
            let (draft, mut ignored) = parse::<DescriptorCollectionDraft>(&req.input_json)?;
            if draft.descriptors.len() > 128 {
                return Err("RUNE-WEB-LIMIT collection exceeds 128 descriptors".into());
            }
            let doc = draft.validate_with_codes(
                "RUNE-WEB-COLLECTION-ID",
                "RUNE-WEB-COLLECTION-VERSION",
                "RUNE-WEB-DUPLICATE",
            )?;
            // CollectionDraft alone checks collection identity/duplicates. Recheck each
            // member through DescriptorDraft before claiming descriptor compatibility.
            let raw: Value = serde_json::from_str(&req.input_json).map_err(|e| e.to_string())?;
            for (i, item) in raw["descriptors"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                let (member, member_ignored) = parse::<DescriptorDraft>(&item.to_string())?;
                ignored.extend(
                    member_ignored
                        .into_iter()
                        .map(|p| format!("descriptors.{i}.{p}")),
                );
                validate_descriptor(member).map_err(|e| format!("descriptors.{i}: {e}"))?;
            }
            for member in &doc.descriptors {
                profile_check(profile, member)?;
            }
            ignored.sort();
            ignored.dedup();
            let artifact = match profile.profile_id.as_str() {
                "rune.documentation_packet_json" => encode(
                    &DocumentationPacketDocument::from_collection(profile, doc.clone()),
                )?,
                "rune.data_contract_json" => {
                    encode(&DataContractDocument::from_collection(profile, doc.clone()))?
                }
                _ => encode(&GeneratedCollectionArtifactDocument {
                    profile_id: profile.profile_id.clone(),
                    profile_version: profile.profile_version.clone(),
                    output_artifact_kind: profile.output_artifact_kind.clone(),
                    collection: doc.clone(),
                })?,
            };
            let adapter_catalog = AdapterCatalog::approved();
            let adapter = adapter_catalog
                .find("rune.review_packet_json")
                .ok_or("RUNE-WEB-ADAPTER unavailable")?;
            let review = match adapter.validate_collection_with_codes(
                &doc,
                AdapterCompatibilityCodes {
                    unsupported_kind: "RUNE-WEB-ADAPTER-KIND",
                    unsupported_invariant: "RUNE-WEB-ADAPTER-INVARIANT",
                    unsupported_trace_link: "RUNE-WEB-ADAPTER-TRACE",
                    unsupported_extension: "RUNE-WEB-ADAPTER-EXTENSION",
                },
            ) {
                Ok(()) => {
                    json!({"status":"compatible","artifact_json":encode(&ReviewPacketDocument::from_collection(adapter, &doc))?})
                }
                Err(message) => json!({"status":"unsupported","message":message}),
            };
            (
                encode(&doc)?,
                ignored,
                encode(&CheckCollectionReportDocument::compatible(profile, &doc))?,
                artifact,
                Some(encode(&doc.inventory())?),
                review,
            )
        }
        _ => return Err("RUNE-WEB-KIND choose descriptor or collection".into()),
    };
    Ok(
        json!({"schema":"rune.browser-report.v1","ok":true,"kind":req.kind,"profile":req.profile,
        "input_json":req.input_json,"normalized_json":normalized,"ignored_fields":ignored,"check_json":check,
        "artifact_json":artifact,"inventory_json":inventory,"review":review,
        "boundary":"Metadata and profile compatibility only. Field constraints and invariant text are retained declarations, not executed checks. No Rust compilation, source scanning, runtime inspection, authorization, mutation, or host execution.",
        "json_policy":"Duplicate known object keys are rejected by typed deserialization. Unknown fields are ignored and listed; duplicate unknown keys may be listed once. Original input is retained separately; normalized output contains only recognized fields."}),
    )
}

pub fn replay(text: &str) -> String {
    match work(text) {
        Ok(value) => value.to_string(),
        Err(message) => {
            json!({"schema":"rune.browser-report.v1","ok":false,"diagnostic":{"message":message}})
                .to_string()
        }
    }
}
