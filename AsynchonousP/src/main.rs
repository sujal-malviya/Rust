// #[tokio::main]
// async fn main() {
//     get_data().await;
// }

// async fn get_data() {
//     println!("Fetching data....");
// }

use std::future::Future;
use futures::{FutureExt, StreamExt, stream};
async fn calculate() -> i32 {
    println!("Calculating...");
    10 + 20
}

#[tokio::main]
async fn main() {
    // let result = calculate();

    // println!("Future created");

    // let value = result.await;

    // println!("Result: {}", value);

    // taskone().await;
    // tasktwo().await;

    // let taskone = tokio::spawn(async {
    //     println!("Task one Started ");
    //     println!("Task one Over");
    //     tokio::time::sleep(
    //     std::time::Duration::from_secs(3)
    //     ).await;
    // });
    // let tasktwo = tokio::spawn(async {
    //     println!("Task two Started");
    //     println!("Task two Over");
    //     tokio::time::sleep(
    //     std::time::Duration::from_secs(1)   
    //     ).await;
    // });

    // taskone.await.unwrap();
    // tasktwo.await.unwrap();

    // tokio::join!(
    //     taskone(),
    //     tasktwo(),
    //     taskthree(),
    //     taskfour()
    // );

    // tokio::select! {
    //     _ = taskone() => {
    //         println!("Task one Finished!");
    //     }

    //     _ = tasktwo() => {
    //         println!("Task two Finished!");
    //     }

    //     _ = taskthree() => {
    //         println!("Task three finished!");
    //     }
    // }

    // let result = tokio::time::timeout(
    //     std::time::Duration::from_secs(3),
    //     fetch_data()
    // ).await;

    // match result {
    //     Ok(_) => println!("Operation completed successfully"),
    //     Err(_) => println!("Operation timed out!"),
    // }

    // let mut numbers = stream::iter(vec![10, 20, 30, 40, 50]);

    // while let Some(value) = numbers.next().await {
    //     println!("Value: {}", value);
    // }

//     our exercise
// Modify the program to:
// 1. Create a Stream containing 5, 10, 15, 20, 25.
// 2. Read each value using .next().await.
// 3. Print only values greater than 10.

    // let mut numbers = stream::iter(vec![5,10,15,20,25]);

    // while let Some(value) = numbers.next().await {
    //     if value > 10 {
    //         println!("Value: {}",value);
    //     }
    // }

    // let mut numbers = stream::iter(vec![5, 10, 15, 20, 25])
    //     .filter(|value| futures::future::ready(*value > 10))
    //     .map(|value| value*2);

    // let mut sum =0 ;
    // while let Some(value) = numbers.next().await {
    //     sum += value;
    // }
    // println!("SUM = {}",sum);

    // let  number = stream::iter(vec![10,20,30,40]).map(|value|value*3);

    // number.for_each(|value|async move {
    //     println!("Value: {}",value);
    // }).await;

    //  let requests = stream::iter(vec![
    //     (1, 4),
    //     (2, 2),
    //     (3, 3),
    //     (4, 1),
    // ]);

    // let results = requests
    //     .map(|(id, seconds)| fetch_data(id, seconds))
    //     .buffer_unordered(4)
    //     .collect::<Vec<u32>>()
    //     .await;

    // println!("Results: {:?}", results);

    // let result = stream::iter(vec![
    //     (1,5),
    //     (2,4),
    //     (3,3),
    //     (4,2),
    //     (5,1),
    // ]);

    // let result = result.map(|(id,seconds)|fetch_data(id,seconds))
    // .buffered(2)
    // .collect::<Vec<u32>>()
    // .await;

    // println!("Result: {:?}",result);
    // println!("Main Completed");

    // let result = tokio::try_join!(
    //     task_one(),
    //     task_two()
    // );

    // match result {
    //     Ok((a, b)) => println!("Results: {}, {}", a, b),
    //     Err(error) => println!("Error: {}", error),
    // }
    // let tasks: Vec<futures::future::BoxFuture<'static, Result<i32, String>>>  = vec![
    //     task_onee().boxed(),
    //     tasktwoo().boxed(),
    //     taskthreee().boxed(),
    //     taskfourr().boxed(),
    //     taskfive().boxed(),
    // ];
    
    // let result = futures::future::try_join_all(tasks).await;

    //  match result {
    //     Ok(values) => println!("Values: {:?}", values),
    //     Err(error) => println!("Error: {}", error),
    // }

    
    // let result = tokio::try_join!(
    //     task_onee(),
    //     tasktwoo(),
        
    // );

    // match result {
    //     Ok((a,b)) =>  println!("Value: {} , {}",a,b),
    //     Err(error) => 
    //         println!("Error: {}",error),
    //     }

    
        
}

// async fn taskone() {
//     println!("Task One Started");
//     tokio::time::sleep(std::time::Duration::from_secs(5)).await;
//     println!("Task One Completed");
    
// }

// async fn tasktwo() {
//     println!("Task two Started");
//     tokio::time::sleep(std::time::Duration::from_secs(3)).await;
//     println!("Task two Completed");
    
// }
async fn task_one() -> Result<i32, String> {
    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    Ok(100)
}

async fn task_two() -> Result<i32, String> {
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    Ok(200)
}


async fn taskthree() {
    println!("Task three Started");
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Task three Completed");
    
}

async fn taskfour() {
    println!("Task four Started");
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("Task four Completed");
    
}



// Your exercise
// Modify the example:
// - Task One sleeps for 5 seconds.
// - Task Two sleeps for 3 seconds.
// - Task Three sleeps for 1 second.
// Use tokio::select! with all three tasks.


// Your exercise
// Change the example:
// - Make fetch_data() sleep for 1 second.
// - Set the timeout to 3 seconds.

// async fn fetch_data() {
//     println!("Fetching Data...");
//     tokio::time::sleep(std::time::Duration::from_secs(1)).await;
//     println!("Data Recieved!");
// }

async fn fetch_data(id: u32, seconds: u64) -> u32 {
    println!("Request {} Started", id);

    tokio::time::sleep(std::time::Duration::from_secs(seconds)).await;

    println!("Request {} Completed", id);

    id * 10
}


// Your exercise
// Modify the example:
// - Create 5 requests.
// - Use buffer_unordered(2).
// - Give each request a different sleep duration.
// - Collect the results into a vector.

// Handling errors in async operations
// Let's learn try_join!.

// Your exercise
// Modify task_two() so that it returns:
// Err(String::from("Task two failed"))


// Keep task_one() unchanged.

async fn task_onee() -> Result<i32,String> {
    tokio::time::sleep(std::time::Duration::from_secs(4)).await;
    Ok(100)
}


async fn tasktwoo() -> Result<i32,String> {
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    Ok(200)
}

async fn taskthreee() -> Result<i32,String> {
    tokio::time::sleep(std::time::Duration::from_secs(4)).await;
    Ok(300)
}


async fn taskfourr() -> Result<i32,String> {
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    Ok(400)
}

async fn taskfive() -> Result<i32,String> {
    tokio::time::sleep(std::time::Duration::from_secs(4)).await;
    Ok(500)
}