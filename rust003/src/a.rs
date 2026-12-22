// Challenge 1 — Print array elements

// Given:
// let arr = [5, 10, 15, 20, 25];

// Print every element using a for loop.
// pub fn printArray() {
//     let arr:[i32; 5] = [5,10,15,20,25];
//     print!("{:?}",arr);
// }

// challenge 2 — Sum of array elements

// Given:
// let arr = [10, 20, 30, 40, 50];

// Calculate and print the sum: 150.

// pub fn sum_of_array() -> i32{
//     let arr:[i32; 5] = [10,20,30,40,50];
//     let mut sum = 0;
//     for i in arr {
//         sum += i;
//     }
//     sum
// }

// Challenge 3 — Find the largest number

// Given:
// let arr = [12, 45, 7, 89, 23];

// Find the largest number without using a built-in maximum function.

// pub fn largest_num() ->i32{
//     let arr:[i32; 5] = [12,45,7,89,23];
//     let mut largest = arr[0];
//     for i in 0..arr.len() {
//         if arr[i] > largest {
//             largest = arr[i];
//         }
//     }
//     largest
// }

// Challenge 4 — Reverse an array

// Given:
// let arr = [1, 2, 3, 4, 5];

// Print:
// 5 4 3 2 1

// pub fn reverse_arr() {
//     let mut arr:[i32;  5] = [1,2,3,4,5];

//     let mut i = 0;
//     let mut j =arr.len()-1;

//     while i<j {
//         let tmp = arr[i];
//         arr[i] = arr[j] ;
//         arr[j] = tmp;
//         i += 1;
//         j -= 1;
//     }

//     for i in arr {
//         print!("{} ",i);
//     }
// }

// Challenge 5 — Count even and odd elements

// Given:
// let arr = [10, 15, 20, 25, 30, 35];

// Count how many elements are even and how many are odd.

pub fn count_num() {
    let arr: [i32; 6] = [10, 15, 20, 25, 30, 35];

    let mut even_count = 0;
    let mut odd_count = 0;

    for i in arr {
        if i % 2 == 0 {
            even_count += 1;
        } else {
            odd_count += 1;
        }
    }

    print!("Even Count : {even_count}\nOdd Count : {odd_count}");
}
