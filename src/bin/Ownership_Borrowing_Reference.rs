fn main(){
    // let _a = String::from("hello");
    // let _b = _a;
    // println!("_b = {}", _b);
    let s = String::from("hello");
    takes_ownership(s);
    fn takes_ownership(some_string: String) {
        println!("some_string = {}", some_string);
    }
    //references
    let s1 = String::from("hello");
    let len = caculate_len(&s1);
    println!("len = {}", len);
    fn caculate_len(some_string: &String) -> usize {
        let length = some_string.len();
        length
        
    }

}