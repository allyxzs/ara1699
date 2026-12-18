
use std::collections::BTreeMap;
#[derive(Clone,Debug,PartialEq)]
pub enum Json{Null,Bool(bool),Num(f64),Str(String),Arr(Vec<Json>),Obj(BTreeMap<String,Json>)}
impl Json{
 pub fn get(&self,k:&str)->Option<&Json>{if let Json::Obj(m)=self{m.get(k)}else{None}}
 pub fn s(&self)->String{if let Json::Str(v)=self{v.clone()}else{String::new()}}
 pub fn f(&self)->f64{if let Json::Num(v)=self{*v}else{0.0}}
 pub fn arr(&self)->Vec<Json>{if let Json::Arr(v)=self{v.clone()}else{vec![]}}
 pub fn dump(&self)->String{match self{Json::Null=>"null".into(),Json::Bool(b)=>b.to_string(),
  Json::Num(v)=>if v.fract()==0.0{format!("{}",*v as i64)}else{format!("{:.2}",v)},
  Json::Str(s)=>format!("\"{}\"",esc(s)),
  Json::Arr(v)=>format!("[{}]",v.iter().map(|x|x.dump()).collect::<Vec<_>>().join(",")),
  Json::Obj(m)=>format!("{{{}}}",m.iter().map(|(k,v)|format!("\"{}\":{}",esc(k),v.dump())).collect::<Vec<_>>().join(","))}}
}
pub fn esc(s:&str)->String{s.chars().flat_map(|c|match c{'"'=>vec!['\\','"'],'\\'=>vec!['\\','\\'],'\n'=>vec!['\\','n'],'\r'=>vec!['\\','r'],'\t'=>vec!['\\','t'],c if (c as u32)<0x20=>format!("\\u{:04x}",c as u32).chars().collect(),c=>vec![c]}).collect()}
pub fn obj(pairs:Vec<(&str,Json)>)->Json{Json::Obj(pairs.into_iter().map(|(k,v)|(k.to_string(),v)).collect())}
pub fn parse(txt:&str)->Result<Json,String>{let b:Vec<char>=txt.chars().collect();let mut i=0usize;let v=value(&b,&mut i)?;ws(&b,&mut i);if i!=b.len(){return Err("trailing data".into())}Ok(v)}
fn ws(b:&[char],i:&mut usize){while *i<b.len()&&b[*i].is_whitespace(){*i+=1}}
fn value(b:&[char],i:&mut usize)->Result<Json,String>{ws(b,i);match b.get(*i){None=>Err("unexpected end".into()),
 Some('{')=>{*i+=1;let mut m=BTreeMap::new();ws(b,i);if b.get(*i)==Some(&'}'){*i+=1;return Ok(Json::Obj(m))}
  loop{let k=match value(b,i)?{Json::Str(s)=>s,_=>return Err("object key".into())};ws(b,i);
   if b.get(*i)!=Some(&':'){return Err("expected :".into())}*i+=1;let v=value(b,i)?;m.insert(k,v);ws(b,i);
   match b.get(*i){Some(',')=>{*i+=1}Some('}')=>{*i+=1;break}_=>return Err("expected , or }".into())}}Ok(Json::Obj(m))}
 Some('[')=>{*i+=1;let mut v=vec![];ws(b,i);if b.get(*i)==Some(&']'){*i+=1;return Ok(Json::Arr(v))}
  loop{v.push(value(b,i)?);ws(b,i);match b.get(*i){Some(',')=>{*i+=1}Some(']')=>{*i+=1;break}_=>return Err("expected , or ]".into())}}Ok(Json::Arr(v))}
 Some('"')=>{*i+=1;let mut s=String::new();loop{match b.get(*i){None=>return Err("unterminated string".into()),
   Some('"')=>{*i+=1;break}Some('\\')=>{*i+=1;match b.get(*i){Some('n')=>s.push('\n'),Some('t')=>s.push('\t'),Some('r')=>s.push('\r'),
    Some('u')=>{let h:String=b[*i+1..(*i+5).min(b.len())].iter().collect();let cp=u32::from_str_radix(&h,16).unwrap_or(0xfffd);
     s.push(char::from_u32(cp).unwrap_or('\u{fffd}'));*i+=4}
    Some(c)=>s.push(*c),None=>return Err("bad escape".into())}*i+=1}
   Some(c)=>{s.push(*c);*i+=1}}}Ok(Json::Str(s))}
 Some('t')=>lit(b,i,"true",Json::Bool(true)),Some('f')=>lit(b,i,"false",Json::Bool(false)),
 Some('n')=>lit(b,i,"null",Json::Null),
 Some(_)=>{let st=*i;while *i<b.len()&&"-+0123456789.eE".contains(b[*i]){*i+=1}
  b[st..*i].iter().collect::<String>().parse::<f64>().map(Json::Num).map_err(|_|"bad number".to_string())}}}
fn lit(b:&[char],i:&mut usize,w:&str,v:Json)->Result<Json,String>{if b[*i..].iter().collect::<String>().starts_with(w){*i+=w.len();Ok(v)}else{Err("bad literal".into())}}
