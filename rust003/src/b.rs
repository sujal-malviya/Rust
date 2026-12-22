//  Mini-project: Student Marks Analyzer
// After these exercises, we'll build this project using arrays and loops.
// Student Marks Analyzer

// The program will:
// - Store marks of five students.
// - Calculate total marks.
// - Calculate average marks.
// - Find the highest and lowest marks.
// - Count students who passed and failed.
// - Display a simple result report.

pub fn mark_anaylyzer() {
    println!("Student Mark Analyzer");

    let arr: [u32; 5] = [65, 70, 81, 91, 25];

    let mut total_marks = 0;
    for i in arr {
        total_marks += i;
    }

    let average_mark = total_marks as f64 / 5 as f64;
    // println!("Total Marks : {total_marks}\nAverage Marks: {average_mark}");

    let mut highest = arr[0];
    let mut lowest = arr[0];

    for i in 0..arr.len() {
        if arr[i] > highest {
            highest = arr[i];
        }
    }

    for i in 0..arr.len() {
        if arr[i] < lowest {
            lowest = arr[i];
        }
    }

    // println!("Highest Marks is : {highest}\nLowest Marks is {lowest}");

    let mut pass_count = 0;
    let mut fail_count = 0;

    for i in arr {
        if i > 60 {
            pass_count += 1;
        } else {
            fail_count += 1;
        }
    }

    // println!("Pass Count : {pass_count}\n Fail Count : {fail_count}");

    println!("SAMPLE REPORT ");

    println!(
        "Total Marks : {total_marks}\nAverage Marks : {average_mark}\nHighest : {highest}\nLowest : {lowest}\nPass Count : {pass_count}\nFail Count : {fail_count}"
    );
}
