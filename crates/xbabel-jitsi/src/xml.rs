//! Small owned XML tree and builder. Each RFC 7395 WebSocket frame is one complete element.

/// One parsed XML element with its attributes, element children and text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Elem {
    pub name: String,
    pub ns: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Elem>,
    pub text: String,
}

impl Elem {
    pub fn new(name: &str, ns: &str, attrs: &[(&str, &str)]) -> Elem {
        Elem {
            name: name.into(),
            ns: ns.into(),
            attrs: attrs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        }
    }

    pub fn parse(s: &str) -> Result<Elem, String> {
        let doc = roxmltree::Document::parse(s).map_err(|e| format!("{e}"))?;
        Ok(from_node(doc.root_element()))
    }

    pub fn attr(&self, k: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.as_str())
    }

    /// Attribute value, empty when absent.
    pub fn a(&self, k: &str) -> &str {
        self.attr(k).unwrap_or("")
    }

    pub fn child(&self, name: &str) -> Option<&Elem> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn child_ns(&self, name: &str, ns: &str) -> Option<&Elem> {
        self.children.iter().find(|c| c.name == name && c.ns == ns)
    }

    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Elem> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }
}

fn from_node(n: roxmltree::Node) -> Elem {
    let mut e = Elem {
        name: n.tag_name().name().to_string(),
        ns: n.tag_name().namespace().unwrap_or("").to_string(),
        ..Default::default()
    };
    for a in n.attributes() {
        e.attrs.push((a.name().to_string(), a.value().to_string()));
    }
    for c in n.children() {
        if c.is_element() {
            e.children.push(from_node(c));
        } else if c.is_text() {
            e.text.push_str(c.text().unwrap_or(""));
        }
    }
    e
}

pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Minimal builder: `B::new("iq").a("type", "set").c(child).t("text").s()`.
pub struct B {
    name: String,
    attrs: Vec<(String, String)>,
    inner: String,
}

impl B {
    pub fn new(name: &str) -> B {
        B {
            name: name.into(),
            attrs: vec![],
            inner: String::new(),
        }
    }

    pub fn a(mut self, k: &str, v: impl AsRef<str>) -> B {
        self.attrs.push((k.into(), v.as_ref().into()));
        self
    }

    pub fn opt(self, k: &str, v: Option<impl AsRef<str>>) -> B {
        match v {
            Some(v) if !v.as_ref().is_empty() => self.a(k, v),
            _ => self,
        }
    }

    pub fn c(mut self, child: B) -> B {
        self.inner.push_str(&child.s());
        self
    }

    /// Append already-serialized XML.
    pub fn raw(mut self, xml: &str) -> B {
        self.inner.push_str(xml);
        self
    }

    pub fn t(mut self, text: &str) -> B {
        self.inner.push_str(&esc(text));
        self
    }

    pub fn s(&self) -> String {
        let mut out = format!("<{}", self.name);
        for (k, v) in &self.attrs {
            out.push_str(&format!(" {k}=\"{}\"", esc(v)));
        }
        if self.inner.is_empty() {
            out.push_str("/>");
        } else {
            out.push_str(&format!(">{}</{}>", self.inner, self.name));
        }
        out
    }
}
