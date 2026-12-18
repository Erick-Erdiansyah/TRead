use std::fs::File;
use std::io::{Write, stdin};
use std::path::Path;
use std::{error::Error, io};
use terminal_size::{Width, terminal_size};
use zip::ZipArchive;

use crate::library::scan_lib;
use crate::{
    extractor::{extract_chapter, extract_text},
    page_formater::{paginate, wrap_text},
    parser::{find_package, parse_package},
};

pub fn ui() -> Result<(), Box<dyn Error>> {
    let lib_path = Path::new("./books");

    let books = scan_lib(lib_path)?;

    for (index, book) in books.iter().enumerate() {
        let name = book.file_name().unwrap().to_string_lossy();
        println!("[{}] {}", index + 1, name)
    }

    if books.is_empty() {
        println!("Your library is empty.");
        return Ok(());
    }

    print!("\nSelect a book: ");
    io::stdout().flush()?;

    let mut input = String::new();
    stdin().read_line(&mut input)?;

    let selection: usize = input.trim().parse()?;

    if selection == 0 || selection > books.len() {
        println!("Invalid selection.");
        return Ok(());
    }

    let selected_book = &books[selection - 1];

    println!("Opening: {}", selected_book.display());


    let file = File::open(&selected_book)?;
    let mut archive = ZipArchive::new(file)?;

    let package_path = find_package(&mut archive)?;

    println!("Package: {package_path}\n");

    let book = parse_package(&mut archive, &package_path)?;

    println!("========== METADATA ==========");
    println!("Title:    {:?}", book.title);
    println!("Author:   {:?}", book.author);
    println!("Language: {:?}", book.language);

    // println!("\n========== MANIFEST ==========");

    // for item in &book.manifest {
    //     println!("[{}] {} ({})", item.id, item.href, item.media_type);
    // }

    let mut full_text = String::new();

    for (index, chapter) in book.spine.iter().enumerate() {
        let content = extract_chapter(&mut archive, &package_path, chapter)?;

        let text = extract_text(&content);

        full_text.push_str(&format!(
            "\n\n========== ITEM {} ==========\n\n{}\n",
            index + 1,
            text
        ));
    }

    let width = terminal_size()
        .map(|(Width(w), _)| w as usize)
        .unwrap_or(80);

    // margin
    let width = width.saturating_sub(4).max(20);

    let wrapped_text = wrap_text(&full_text, width);

    let pages = paginate(&wrapped_text, 20);

    if pages.is_empty() {
        println!("This EPUB contains no readable text.");
        return Ok(());
    }

    let mut current_page = 0;
    let mut input = String::new();

    loop {
        print!("\x1B[2J\x1B[H");

        println!("========== EPUB READER ==========");
        println!("Page {} / {}", current_page + 1, pages.len());
        println!("---------------------------------\n");

        println!("{}", pages[current_page]);

        println!("\n---------------------------------");
        print!("[n] Next  [p] Previous  [q] Quit > ");
        io::stdout().flush()?;

        input.clear();
        io::stdin().read_line(&mut input)?;

        match input.trim() {
            "n" if current_page + 1 < pages.len() => {
                current_page += 1;
            }
            "p" if current_page > 0 => {
                current_page -= 1;
            }
            "q" => break,
            _ => continue,
        }
    }

    Ok(())
}
