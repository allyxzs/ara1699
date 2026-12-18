
use ara1699::{core,json,web};
fn main(){let args:Vec<String>=std::env::args().skip(1).collect();
 let mut lang="en".to_string();let mut rest:Vec<String>=vec![];let mut i=0;
 while i<args.len(){if args[i]=="--lang"&&i+1<args.len(){lang=args[i+1].clone();i+=2}else{rest.push(args[i].clone());i+=1}}
 if !["en","pt","es"].contains(&lang.as_str()){eprintln!("--lang en|pt|es");std::process::exit(2)}
 match rest.first().map(|s|s.as_str()).unwrap_or("demo"){
  "--version"|"version"=>println!("ara1699 1.0.0"),
  "demo"=>println!("{}",core::demo().dump()),
  "search"=>{let f=rest.get(1).map(|s|s.as_str()).unwrap_or("exemplo/search.json");
   let txt=std::fs::read_to_string(f).unwrap_or_else(|e|{eprintln!("{}",e);std::process::exit(1)});
   match json::parse(&txt).and_then(|v|core::analyze(&v)){Ok(v)=>println!("{}",v.dump()),
    Err(e)=>{eprintln!("error: {}",e);std::process::exit(1)}}}
  "grafico"=>{let svg=core::chart();match rest.get(1){Some(p)=>std::fs::write(p,svg).expect("write chart"),None=>print!("{}",svg)}}
  "serve"=>web::serve().expect("serve"),
  _=>{eprintln!("usage: ara1699 [demo|search <file>|grafico [path]|serve|--version] [--lang en|pt|es]");std::process::exit(2)}}}
