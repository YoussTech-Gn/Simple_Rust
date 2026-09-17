use crate::catalog::books::new_book;
use crate::member::{Member , borrow_book};

#[allow(unused)]
mod catalog {
    pub mod books{
        #[derive(Debug)]
        pub struct Book{
            pub title : String,
            pub isbn : String,
            copies_av : i32
        }
        pub  fn new_book(title :String , isbn : String , copies_av :i32  ) -> Book{
            Book { title, isbn , copies_av}
        }
        impl Book {
            pub fn reduce_copy(&mut self){
                if self.copies_av > 0 {
                    self.copies_av -= 1;
                }else {
                    println!("out Stock")
                }
            }
            pub fn copies_left(&self) -> i32{
                self.copies_av
            }
        }
    }
    pub fn checkout(book : &mut books::Book){
        book.reduce_copy();
    }
}

mod member{
    #[derive(Debug)]
    pub struct Member{
        pub name : String,
    }
    pub  fn borrow_book(member : &self::Member , book :&mut crate::catalog::books::Book){
        crate::catalog::checkout(book);
    }
}
fn main() {
    let mut book1 = new_book(String::from("العادات السبعة"), String::from("Seven"), 10);
    let first_mem = Member{
        name : String::from("Mouhamed"),
    };
    borrow_book(&first_mem, &mut book1);
    println!("Copies left : {}" , book1.copies_left())

}