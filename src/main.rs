use crate::html::parse;

pub mod dom;
pub mod draw;
pub mod html;

fn main() {
    let html = "<div><div class=\"test\">Hey</div><div>";
    // let html = "<head><title>Parser</title></head><body><div id=\"main\" class=\"container\"><a href=\"http://localhost:3000\"><p>Hello Rust</p></a></div></body>";

    let result = parse(html.to_string());
    draw::draw_node(&result, 0);
}
