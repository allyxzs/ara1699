
pub fn chart_svg(title:&str,bars:&[(String,f64)],accent:&str)->String{
 let max=bars.iter().map(|b|b.1).fold(1.0f64,f64::max);let h=90+bars.len()*44;
 let mut s=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"{}\" viewBox=\"0 0 860 {}\"><rect width=\"860\" height=\"{}\" fill=\"#0b1220\"/><text x=\"36\" y=\"48\" font-family=\"sans-serif\" font-size=\"28\" font-weight=\"bold\" fill=\"#fff\">{}</text>",h,h,h,crate::json::esc(title));
 for (i,(label,v)) in bars.iter().enumerate(){let y=78+i*44;let w=(v/max*520.0).round();
  s+=&format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#cbd5e1\">{}</text><rect x=\"300\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#fff\">{:.0}</text>",y+17,crate::json::esc(label),y,w,accent,312.0+w,y+17,v);}
 s+"</svg>\n"}
