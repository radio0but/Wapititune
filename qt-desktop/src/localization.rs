// SPDX-License-Identifier: AGPL-3.0-only
//! Presentation-only translations; raw statuses remain available to legacy
//! control flow. Placeholder substitution is single-pass: a literal "%2"
//! in a filename, error or other argument is never interpreted again.
use cxx_qt_lib::QString;

pub(crate) fn status(raw: &QString) -> QString {
    crate::backend::qobject::translate_ui_status(raw)
}
pub(crate) fn status_fragment(text: &str) -> String {
    status(&QString::from(text)).to_string()
}
// Marker discovered by translations/update.py.
pub(crate) const fn status_template(text: &str) -> &str { text }
pub(crate) fn formatted_status(template: &str, args: &[String]) -> QString {
    QString::from(render_placeholders(&status_fragment(template), args).as_str())
}

// Worker results carry raw French diagnostics and structured presentation
// arguments without using Qt from a worker thread.
pub(crate) struct Message {
    raw: String,
    parts: Vec<Part>,
}
struct Part {
    source: String,
    args: Vec<String>,
    translatable:Vec<usize>,
}
impl From<&str> for Message {
    fn from(raw: &str) -> Self {
        Self { raw:raw.into(),parts:vec![Part{source:raw.into(),args:vec![],translatable:vec![]}] }
    }
}
impl Message {
    pub(crate) fn formatted(raw:String,template:&str,args:Vec<String>)->Self {
        Self{raw,parts:vec![Part{source:template.into(),args,translatable:vec![]}]}
    }
    pub(crate) fn localized_terms(mut self,indices:&[usize])->Self {
        if let Some(part)=self.parts.last_mut(){part.translatable=indices.to_vec();}
        self
    }
    pub(crate) fn append(&mut self,raw:&str,template:&str,args:Vec<String>){
        self.raw.push_str(raw);
        self.parts.push(Part{source:template.into(),args,translatable:vec![]});
    }
    pub(crate) fn into_display(self)->(QString,QString) {
        let presentation=self.parts.iter().map(|p|if p.args.is_empty(){status_fragment(&p.source)}else{
            let args=p.args.iter().enumerate().map(|(i,value)|if p.translatable.contains(&i){status_fragment(value)}else{value.clone()}).collect::<Vec<_>>();
            formatted_status(&p.source,&args).to_string()
        }).collect::<String>();
        (QString::from(self.raw.as_str()),QString::from(presentation.as_str()))
    }
}

fn render_placeholders(template: &str, args: &[String]) -> String {
    let mut result = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(index) = rest.find('%') {
        result.push_str(&rest[..index]);
        rest = &rest[index + 1..];
        if let Some(digit @ b'1'..=b'9') = rest.as_bytes().first().copied() {
            if let Some(value) = args.get((digit - b'1') as usize) {
                result.push_str(value);
                rest = &rest[1..];
                continue;
            }
        }
        result.push('%');
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_is_single_pass_and_preserves_literal_data() {
        assert_eq!(render_placeholders("%2 · %1 · %3 · 50%", &["/local/%2/é".into(), "<%1>".into()]), "<%1> · /local/%2/é · %3 · 50%");
    }
}
