pub mod library {
    // Define the writers module within the library module
    pub mod writers {
        use super::books::Book;

        #[derive(Debug)]
        pub struct Writer {
            pub first_name: String,
            pub last_name: String,
            pub books: Vec<Book>,
        }
    }

    // Define the books module within the library module
    pub mod books {
        #[derive(Debug)]
        pub struct Book {
            pub title: String,
            pub year: u64,
        }
    }
}

// Function to order books alphabetically by title
pub fn order_books(writer: &mut library::writers::Writer) {
    writer.books.sort_by(|a, b| a.title.cmp(&b.title));
}