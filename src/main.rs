mod plaka_karsilastirma {
    pub fn en_benzer_plaka<'a>(okunan_plaka: &str, plaka_listesi: &[&'a str]) -> Option<&'a str> {
        let mut en_benzer_plaka: Option<&'a str> = None;
        let mut en_yuksek_oran = 0.0;


        for &plaka in plaka_listesi.iter() {
            let oran = jaro_winkler_similarity(okunan_plaka, plaka);

            if oran > en_yuksek_oran {
                en_yuksek_oran = oran;
                en_benzer_plaka = Some(plaka);
            }
        }


        println!("En Yüksek Benzerlik Oranı: %{:.2}", en_yuksek_oran * 100.0);
        en_benzer_plaka
    }
    pub fn jaro_winkler_similarity(s1: &str, s2: &str) -> f64 {

        let s1_chars: Vec<char> = s1.chars().collect();
        let s2_chars: Vec<char> = s2.chars().collect();

        let s1_len = s1_chars.len();
        let s2_len = s2_chars.len();

        if s1_len == 0 {
            return if s2_len == 0 { 1.0 } else { 0.0 };
        }


        let match_distance = (s1_len.max(s2_len) / 2).saturating_sub(1);


        let mut s1_matches = vec![false; s1_len];
        let mut s2_matches = vec![false; s2_len];

        let mut matches = 0;
        let mut transpositions = 0;


        for i in 0..s1_len {
            // C#'daki Math.Max(0, ...) ve Math.Min(...)
            let start = i.saturating_sub(match_distance);
            let end = (i + match_distance + 1).min(s2_len);

            for j in start..end {
                if s2_matches[j] { continue; }
                if s1_chars[i] != s2_chars[j] { continue; }

                s1_matches[i] = true;
                s2_matches[j] = true;
                matches += 1;
                break;
            }
        }

        if matches == 0 {
            return 0.0;
        }


        let mut k = 0;
        for i in 0..s1_len {
            if !s1_matches[i] { continue; }
            while !s2_matches[k] { k += 1; }
            if s1_chars[i] != s2_chars[k] { transpositions += 1; }
            k += 1;
        }


        let m = matches as f64;
        let t = transpositions as f64 / 2.0;
        let jaro = ((m / s1_len as f64) + (m / s2_len as f64) + ((m - t) / m)) / 3.0;

        // Winkler iyileştirmesi
        let mut prefix = 0;
        let min_len = 4.min(s1_len.min(s2_len));

        for i in 0..min_len {
            if s1_chars[i] == s2_chars[i] {
                prefix += 1;
            } else {
                break;
            }
        }

        jaro + (prefix as f64 * 0.1 * (1.0 - jaro))
    }
}

fn main() {
    let okunan = "34ABC123";

    let liste = vec!["34ABC135", "34ABC1235", "35ABC999", "34ABD123", "33XYZ789"];


    let en_benzer = plaka_karsilastirma::en_benzer_plaka(okunan, &liste);

    if let Some(plaka) = en_benzer {
        println!("En benzer plaka: {}", plaka);
    } else {
        println!("Benzer plaka bulunamadı.");
    }
}