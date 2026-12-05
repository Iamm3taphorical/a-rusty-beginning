struct Book {
    title: String,
    pages: u16,
}

impl Book {
    // Associated function: called with Book::new; often used as a constructor.
    fn new(title: &str, pages: u16) -> Self {
        Self {
            title: String::from(title),
            pages,
        }
    }

    // Method: its first parameter is `&self`, a shared borrow of this Book.
    fn summary(&self) -> String {
        format!("'{}' has {} pages", self.title, self.pages)
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for Book {
    fn describe(&self) -> String {
        format!("Book: {}", self.summary())
    }
}

struct Library {
    name: String,
    books: Vec<Book>, // Composition: a Library contains a collection of Books.
}

impl Library {
    fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            books: Vec::new(),
        }
    }

    fn add_book(&mut self, book: Book) {
        self.books.push(book);
    }

    fn show_books(&self) {
        println!("{} library:", self.name);
        for book in &self.books {
            println!("- {}", book.describe()); // Trait behavior via a shared interface.
        }
    }
}

fn main() {
    let mut library = Library::new("Community");
    library.add_book(Book::new("The Rust Journey", 120));
    library.add_book(Book::new("Small Steps", 84));
    library.show_books();
}
