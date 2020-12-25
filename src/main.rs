use csv::{Reader, Writer};
use std::fs::File;
use serde::Serialize;

#[derive(Serialize)]
struct SpunRecord<'a> {
    id: &'a str,
    field: &'a str,
    value: &'a str,
}

fn get_csv(path: &str) -> csv::Result<Reader<File>> {
    Reader::from_path(path)
}

fn transform(reader: &mut Reader<File>, writer: &mut Writer<File>) -> std::io::Result<()> {
    let fields = reader.headers()
        .expect("Should have at least header row").clone();
    let records = reader.records();

    for rec in records {
        let r = rec.expect("Couldn't get the record");
        for i in 1..fields.len() {
            let id = r.get(0).expect("Have to have id");
            let field = fields.get(i)
                .expect(&format!("Have to have field name at index {}", i));
            let value = r.get(i).expect(&format!("Have to have value for field {}", field));
            let spun = SpunRecord {
                id,
                field,
                value,
            };

            writer.serialize(spun)?
        }
    }

    writer.flush()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let in_file = args[1].as_str(); // args.pop().expect("Need to have input file");
    let out_file = args[2].as_str(); // args.pop().expect("Need to have output file");
    let mut reader = get_csv(&in_file).expect(
        &format!("Error getting reader for file {}", in_file));
    let mut writer = Writer::from_path(out_file).expect(
        &format!("Error getting writer for file {}", out_file));

    transform(&mut reader, &mut writer).unwrap();
}
