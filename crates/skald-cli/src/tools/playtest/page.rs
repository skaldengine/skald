//! Der Bericht als eine Seite ohne Netz: Daten und Zeichencode stecken in der Datei, Bilder liegen daneben.
use serde_json::Value;

pub fn html(r: &Value) -> String {
    // Ein `</script>` in einer Fehlermeldung darf die Seite nicht beenden
    let data = r.to_string().replace("</", "<\\/");
    include_str!("page.html").replace("/*DATA*/null", &data)
}
