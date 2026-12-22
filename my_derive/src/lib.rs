use proc_macro::{TokenStream, TokenTree};

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro(input: TokenStream) -> TokenStream {

    let mut input_iter = input.into_iter();

    // Skip the `struct` keyword
    input_iter.next();

    // Extract the struct name
    let name = match input_iter.next() {
        Some(TokenTree::Ident(name)) => name.to_string(),
        _ => panic!("Expected a struct name"),
    };

    let generated = format!(
        "impl HelloMacro for {} {{
            fn hello() {{
                println!(\"Hello from procedural macro!\");
            }}
        }}",
        name
    );

    generated.parse().unwrap()
}