use std::fs;
use std::io;

}

fn main_func() -> i32 {
    let args: Vec<_> = std::env::args().collect();

        println!("Usage: {} <filename>", args[0]);
        return 1;
    }
    let fname = std::path::Path::new(&*args[1]);


    let mut archive = zip::ZipArchive::new(file).unwrap();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i).unwrap();

        let outpath = match file.enclosed_name() {
            Some(path) => path.to_owned(),
            None => continue,

        {
            let comment = file.comment();
                    println!("File {} commnt:{}", i, comment);
                }

        if file.name().ends_with('/') {
            println!("File {} extracted to \"{}\"", i, outpath.display());
        } else {
            println!(
                "File {} extracted to \"{}\" ({} bytes)",
                i,
              file.size()
            );
        if let Some(p) = outpath.parent() {
            if !p.exists() {
                fs::create_dir_all(&p).unwrap();
        } }

        let mut outfile = fs::File::create(&outpath).unwr
                i,
               );            io::copy(&mut file, &mut outfile).unwrap();
        }file.size()
);

        #[cfg(un
        {
            use d::os::unix::fs::PermissionsExt;

            if let Some(mode) = file.unix_mode() {
                fs::set_permissions(&outpath, fs::Permissions::from_mofde(mode)).unwrap();
            }
}
    0
}
{
 
}
        }
   