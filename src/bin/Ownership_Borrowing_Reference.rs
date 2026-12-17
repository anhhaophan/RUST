fn main(){
    // let _a = String::from("hello");
    // let _b = _a;
    // println!("_b = {}", _b);
    let s = String::from("hello");
    takes_ownership(s);
    fn takes_ownership(some_string: String) {
        println!("some_string = {}", some_string);
    }

}