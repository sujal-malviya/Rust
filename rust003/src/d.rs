pub fn string_opr() {
    //borrowed
    let name: &str = "sujal";
    // println!("Name : {name}");

    //growable string
    let mut name_one = String::from("sujal_one");

    name_one.push_str(" hello");
    name_one.push('!');

    // println!("Name : {name_one}");

    // println!("{}",name.len());
    // println!("{}",name_one.len());

    let a = String::from("RUST");
    let b = String::from("RUST");

    // println!("{}",a==b);

    for ch in name.chars() {
        print!("{} ", ch);
    }
}

pub fn reverse_String() {
    let string1 = "Rust Programming";

    for ch in string1.chars().rev() {
        print!("{}", ch);
    }
}

// Challenge 2 — Count vowels and consonants

// Input:
// programming

// Expected:
// - Vowels: 3
// - Consonants: 8

pub fn count_vow_conso() {
    let string1 = String::from("Programming");

    let mut vowel_count = 0;

    let mut consonant_count = 0;

    for ch in string1.chars() {
        if ch == 'a' || ch == 'e' || ch == 'o' || ch == 'i' || ch == 'u' {
            vowel_count += 1;
        } else if ch == 'A' || ch == 'E' || ch == 'I' || ch == 'O' || ch == 'U' {
            vowel_count += 1;
        } else {
            consonant_count += 1;
        }
    }
    println!("VOWEL COUNT : {vowel_count}\n CONSONANT COUNT : {consonant_count}");
}

// Challenge 3 — Check palindrome string

// Input:
// madam

// Output:
// Palindrome

// pub fn is_pallindrome(string:&str) {
//     let result = reverse_str(string);
//     if string == result {
//         println!("It is Palindrome");
//     }
//     else {
//         println!("It is not .")
//     }
// }
// pub fn reverse_str(string:&str)->&str{
//     let mut string:&str= "";

//     for ch in string.chars().rev() {
//         string2.push(ch);
//     }
//     string2
// }

pub fn word_counter(sentence: &str) -> u32 {
    let mut count = 1;

    for ch in sentence.chars() {
        if ch == ' ' {
            count += 1;
        }
    }
    count
}
