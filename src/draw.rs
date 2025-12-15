use crate::dom;

pub fn draw_node(input: &dom::Node, i: u32) {
    match &input.node_type {
        dom::NodeType::Element(v) => {
            let attrs = draw_attrs(&v.attrs);
            println!("<{} {}>", v.tag_name, attrs);

            if !input.children.is_empty() {
                input.children.iter().for_each(|n| draw_node(n, i + 1));
            }

            println!("</{}>", v.tag_name)
        }
        dom::NodeType::Text(text) => println!("{}", text),
    }
}

fn draw_attrs(attrs: &dom::AttrMap) -> String {
    attrs
        .iter()
        .map(|(key, value)| format!("{}=\"{}\"", key, value))
        .collect::<Vec<_>>()
        .join(" ")
}
