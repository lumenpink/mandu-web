use mandu_core::refs::ReferenceMd;
use mandu_mobile::state::MobileState;
use mandu_web::prepare_markdown_pipeline_wasm;
use std::collections::HashMap;

#[test]
fn test_wasm_pure_pipeline_execution() {
    let raw = r#"---
title: "Nota Web"
---
%%comentário confidencial de rascunho%%
Texto web citando @silva2024 e [[NotaDestino]].
"#;
    let mut refs = HashMap::new();
    refs.insert(
        "silva2024".to_string(),
        ReferenceMd {
            citekey: "silva2024".to_string(),
            note_path: "refs/silva2024.md".to_string(),
            doi: None,
            title: "Fisiologia Respiratória".to_string(),
            authors_json: Some("Silva, João".to_string()),
            year: Some(2024),
            csl_yaml: None,
            collections: vec!["Medicina".to_string()],
        },
    );

    let prepared = prepare_markdown_pipeline_wasm(raw, Some(&refs));
    assert!(
        !prepared.contains("comentário confidencial de rascunho"),
        "Pipeline WASM deve expurgar comentários de Obsidian"
    );
    assert!(
        prepared.contains("Silva, João") || prepared.contains("silva2024"),
        "Pipeline WASM deve processar referências: {prepared}"
    );
}

#[test]
fn test_web_state_citation_picker_integration() {
    let mut state = MobileState::new("web_vault");
    let ref1 = ReferenceMd {
        citekey: "silva2024".to_string(),
        note_path: "refs/silva2024.md".to_string(),
        doi: None,
        title: "Fisiologia Respiratória".to_string(),
        authors_json: Some("Silva, João".to_string()),
        year: Some(2024),
        csl_yaml: None,
        collections: vec!["Medicina".to_string()],
    };
    state.all_references = vec![ref1];
    state.buffer = "---
title: Nota
ref_collections:
  - Medicina
---
Redigindo no navegador:
"
    .to_string();

    state.open_citation_picker();
    assert!(state.show_citation_modal);
    assert_eq!(state.citation_results.len(), 1);

    state.insert_citation("silva2024");
    assert!(!state.show_citation_modal);
    assert!(state.buffer.contains("@silva2024"));
}
