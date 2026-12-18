
use ara1699::{core,json};
#[test] fn catalog_has_99_agents_1600_to_1698(){
 assert_eq!(core::CATALOG.len(),99);
 assert_eq!(core::CATALOG.first().unwrap().0,1600);
 assert_eq!(core::CATALOG.last().unwrap().0,1698);
 let d=core::demo();assert_eq!(d.get("total").unwrap().f(),99.0);
 assert_eq!(d.get("catalog_total").unwrap().f(),99.0);}
#[test] fn every_entry_has_name_function_language_port_link(){
 for it in core::catalog_items("",""){
  assert!(!it.get("name").unwrap().s().is_empty());
  assert!(!it.get("detail").unwrap().s().is_empty());
  assert!(["Go","TypeScript","Python","Rust"].contains(&it.get("language").unwrap().s().as_str()));
  let n=it.get("number").unwrap().f() as u32;
  assert_eq!(it.get("port").unwrap().f() as u32,n*10);
  assert_eq!(it.get("url").unwrap().s(),format!("https://github.com/allyxzs/ara{}",n));}}
#[test] fn language_filter_counts(){
 for (lang,count) in [("Go",25.0),("TypeScript",25.0),("Python",25.0),("Rust",24.0)]{
  let v=json::parse(&format!(r#"{{"query":"","lang":"{}"}}"#,lang)).unwrap();
  assert_eq!(core::analyze(&v).unwrap().get("total").unwrap().f(),count, "{}",lang);}}
#[test] fn search_and_bad_language(){
 let v=json::parse(r#"{"query":"ara1600","lang":""}"#).unwrap();
 let d=core::analyze(&v).unwrap();assert_eq!(d.get("total").unwrap().f(),1.0);
 assert!(d.get("items").unwrap().arr()[0].get("name").unwrap().s().contains("Bancada"));
 assert!(core::analyze(&json::parse(r#"{"lang":"Cobol"}"#).unwrap()).is_err());}
#[test] fn chart_is_deterministic(){assert_eq!(core::chart(),core::chart());}

#[test] fn trilingual_page_and_readmes(){
 let page=ara1699::page::PAGE;
 for k in ["title","subtitle","hero","demo","run","input","result","total","average","top","search","filter","all","privacy","language","score","category","detail","open","port","empty","limit"]{
  assert_eq!(page.matches(&format!("\"{}\":",k)).count(),3,"key {}",k);}
 assert!(page.contains("data-lang=\"en\"")&&page.contains("data-lang=\"pt\"")&&page.contains("data-lang=\"es\""));
 assert!(page.contains("localStorage"));
 let en=std::fs::read_to_string("README.md").unwrap();
 assert!(en.contains("README.pt-BR.md")&&en.contains("README.es.md"));
 assert!(std::fs::read_to_string("README.pt-BR.md").unwrap().contains("README.md"));
 assert!(std::fs::read_to_string("README.es.md").unwrap().contains("README.md"));}
#[test] fn health_and_demo_api(){
 let (c,_,b)=ara1699::web::handle("GET","/api/health","");
 assert_eq!(c,200);assert!(b.contains("\"ok\":true"));
 let (c,_,b)=ara1699::web::handle("GET","/api/demo","");
 assert_eq!(c,200);assert!(b.contains("\"total\""));
 let (c,_,_)=ara1699::web::handle("POST","/api/search","{bad");
 assert_eq!(c,400);}
