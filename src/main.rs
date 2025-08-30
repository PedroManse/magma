use magma::Source;

fn main() {
    println!("Hello, world!");
    let s = Source {
        name: "teste".to_string(),
        program: "./test-reader.sh".to_string(),
    };
    dbg!(s.execute("song", Some("band"), 2)).unwrap();
}
