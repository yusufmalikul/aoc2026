use std::collections::HashMap;

fn main() {
	let mut catatan: HashMap<&str, u32> = HashMap::new();
	
	let teks = std::fs::read_to_string("input.txt").unwrap();
	for (_i, baris) in teks.lines().enumerate() {
		/* let ada = catatan.contains_key(baris);
		 if ada {
			let mut jumlah = *catatan.get(baris).unwrap();
			jumlah = jumlah + 1;
			catatan.insert(baris, jumlah);
		} else {
			catatan.insert(baris, 1);
		} */
		*catatan.entry(baris).or_insert(0) += 1;
		
	}
	//println!("{:?}", catatan);
	
	let mut daftar: Vec<(&str, u32)> = catatan.into_iter().collect();
	//println!("{:?}", daftar);
	daftar.sort_by(|b,a| a.1.cmp(&b.1));
	//println!("{:?}", daftar);
	println!("{:?} {:?} {:?}", daftar[0], daftar[1], daftar[2]);
	let n1: u32 = daftar[0].0.parse().unwrap();
	let n2: u32 = daftar[1].0.parse().unwrap();
	let n3: u32 = daftar[2].0.parse().unwrap();
	println!("{}", n1*n2*n3);
	//let jawaban = daftar[0].0 * daftar[1].0 * daftar[2].0;
	//println!("{}", jawaban);
	
	// part 2
	daftar.sort_by(|a,b| a.1.cmp(&b.1));
	println!("{:?}", daftar);
	let n1: u32 = daftar[0].0.parse().unwrap();
	let n2: u32 = daftar[1].0.parse().unwrap();
	let n3: u32 = daftar[2].0.parse().unwrap();
	println!("{}", n1*n2*n3);
}












