use serde_json::Value;

pub fn html(r: &Value) -> String {
    let data = r.to_string().replace("</", "<\\/");
    include_str!("page.html").replace("/*DATA*/null", &data)
}
