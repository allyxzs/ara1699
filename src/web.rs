
use crate::core;use crate::json::{obj,parse,Json};use crate::page::PAGE;
use std::io::{Read,Write};use std::net::TcpListener;
pub fn handle(method:&str,path:&str,body:&str)->(u16,&'static str,String){
 let path=path.split('?').next().unwrap_or(path);
 match (method,path){
  ("GET","/")=>(200,"text/html; charset=utf-8",PAGE.to_string()),
  ("GET","/api/health")=>(200,"application/json",obj(vec![("ok",Json::Bool(true)),("agente",Json::Str("ara1699".into())),("porta",Json::Num(16990.0))]).dump()),
  ("GET","/api/demo")=>(200,"application/json",core::demo().dump()),
  ("POST","/api/search")=>match parse(body).and_then(|v|core::analyze(&v)){
    Ok(v)=>(200,"application/json",v.dump()),
    Err(e)=>(400,"application/json",obj(vec![("error",Json::Str(e))]).dump())},
  _=>(404,"application/json",obj(vec![("error",Json::Str("not found".into()))]).dump())}}
pub fn serve()->std::io::Result<()>{let l=TcpListener::bind(("127.0.0.1",16990))?;
 println!("ARA 1699 at http://127.0.0.1:16990");
 for s in l.incoming(){let mut s=s?;let mut buf=vec![0u8;65536];let mut n=s.read(&mut buf)?;
  let mut req=String::from_utf8_lossy(&buf[..n]).to_string();
  let cl:usize=req.lines().find_map(|x|x.to_lowercase().strip_prefix("content-length:").map(|v|v.trim().parse().unwrap_or(0))).unwrap_or(0);
  while req.split("\r\n\r\n").nth(1).map(|b|b.len()).unwrap_or(0)<cl&&n>0{let m=s.read(&mut buf)?;if m==0{break}n=m;req+=&String::from_utf8_lossy(&buf[..m]);}
  let mut parts=req.split_whitespace();let method=parts.next().unwrap_or("GET").to_string();
  let path=parts.next().unwrap_or("/").to_string();
  let body=req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
  let (code,ct,out)=handle(&method,&path,&body);
  let _=write!(s,"HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ct,out.len(),out);}
 Ok(())}
