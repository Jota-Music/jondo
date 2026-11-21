/// Android cannot read a browser jar (one WebView, no profile on disk), so the
/// panel offers the pasted cookies only.
pub struct Jar {
    pub name: &'static str,
}

pub fn jars() -> Vec<Jar> {
    Vec::new()
}

pub fn header(_jar: &Jar) -> Result<String, String> {
    Err("this platform cannot read a browser session".to_owned())
}
