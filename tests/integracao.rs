
use ara1151::nucleo;
use ara1151::web::PAGINA;
#[test] fn demo_score() { let r = nucleo::demo(); assert_eq!(r.score, 60); assert_eq!(r.weakest, "falls"); }
#[test] fn levels() { assert_eq!(nucleo::assess([2,2,2,2,2]).level, "well supported"); assert_eq!(nucleo::assess([0,0,1,0,0]).level, "needs closer support"); }
#[test] fn parse_json() { assert_eq!(nucleo::parse_areas(r#"{"mobility":2,"falls":1}"#), [2,0,0,1,0]); }
#[test] fn grafico_deterministico() { assert_eq!(nucleo::grafico(), nucleo::grafico()); assert!(nucleo::grafico().contains("falls")); }
#[test] fn trilingue() {
    for s in ["Senior Guide", "Guia de Idosos", "Guía de Mayores", "localStorage", "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "\"en\": {", "\"pt\": {", "\"es\": {"] {
        assert!(PAGINA.contains(s), "missing {}", s);
    }
    for k in ["title","subtitle","demo","run","score","result","items","privacy","disclaimer","language","loading","error","footer"] {
        assert_eq!(PAGINA.matches(&format!("\"{}\":", k)).count(), 3, "key {} in 3 languages", k);
    }
}
#[test] fn readmes_linkam() {
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("não substitui"));
    assert!(std::fs::read_to_string("README.es.md").unwrap().contains("no sustituye"));
}
