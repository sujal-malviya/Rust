use std::thread;
use std::sync::mpsc;
use std::sync::Mutex;
use std::sync::Arc;
pub fn creating_thread() {
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("Child thread: {}",i);
        }
    });
    handle.join().unwrap();
    for i in 1..=5 {
        println!("Main thread: {}",i);
    }

    
}

pub fn thread_impl() {
    
    // let child_thread = thread::spawn(|| {
    //     for i in (10..=50).step_by(10) {
    //         println!("number: {}",i);
            
    //     }
    //     println!("Child Thread Completed!!!");
    // });

    // for  i in 1..=5 {
    //     println!("mainThread: {}",i);
    // }
    // println!("Main Thread Completed!!!");

    // println!("{:?}",child_thread);

    let handle = thread::spawn(|| {
        for i in 1..100 {
            println!("Child: {}", i);
        }
    });
    handle.join().unwrap();
    // handle.join().unwrap();

    println!("Main thread completed");

}
fn sharing_data_with_thread() {

    // here the ownership of main is moved into child thread.
    // let name = String::from("Rust");

    // let handle = thread::spawn(move || {
    // println!("Child: {}", name);
    // });

    // handle.join().unwrap();

    // println!("Main: {}", name);
    

    // here we have cloned the name variable so that the name should be valid inside the main method().
    let name = String::from("Rust");

    let child_name = name.clone();

    let handle = thread::spawn(move || {
        println!("Child: {}", child_name);
    });

    handle.join().unwrap();

    println!("Main: {}", name);
}

pub fn channel_mpsc_impl() {


    // this is used when we want two or more threads to communicate with one anothere so in that case we will use  channels.
    //tx - transmitter(sender) , rx - reciever , mpsc - mulitple producer single consumer .
    //  let (tx, rx) = mpsc::channel();

    // thread::spawn(move || {
    //     let message = String::from("Hello from child thread");
    //     tx.send(message).unwrap();
    // });

    // let received = rx.recv().unwrap();

    // println!("Main received: {}", received);
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
    tx.send(100).unwrap();
    tx.send(200).unwrap();
    tx.send(300).unwrap();
    });

    let first = rx.recv().unwrap();
    let second = rx.recv().unwrap();
    let third = rx.recv().unwrap();

    println!("{} {} {}", first, second, third);

}

//recv will wait until message arrives ro all senders are discontinued .
// whereas in try_rec() it checks immediately and returns ; doesn't wait for a message .
pub fn recv_and_try_rec() {
    let (tx,rx) = mpsc::channel();

    thread::spawn(move || {
        thread::sleep(std::time::Duration::from_secs(2));
        tx.send(100).unwrap();
    });
    println!("{:?}",rx.try_recv());

    thread::sleep(std::time::Duration::from_secs(3));

    println!("{:?}",rx.try_recv());
}


pub fn multiple_message_with_loop() {
    let (tx,rx) = mpsc::channel();

    thread::spawn(move|| {
        for i in 1..=5 {
            tx.send(i).unwrap();
        }
    });

    // for i in 1..=5 {
    //    let temp =  rx.recv().unwrap();
    //    println!("Recieved: {}",temp);
    // }
    for received in rx {
        println!("Received: {}", received);
    }
}

pub fn multiple_producer_single_consumer() {

    let (tx,rx) = mpsc::channel();
    let value = tx.clone();
    thread::spawn(move|| {
        for i in 1..=5 {
            tx.send(i).unwrap();
        }
    });

    thread::spawn(move|| {
        for i in 6..=10 {
            value.send(i).unwrap();
        }
    });
    let mut sum =0;
    for received in rx {
        sum += received;
    }
    println!("Total Sum : {}",sum);

}

pub fn mutex_impl_without_thread() {
    let balance =  Mutex::new(10000);

    {
        let mut amount = balance.lock().unwrap();
        *amount += 3000;
        println!("Amount: {}",*amount);
    }

    println!("Final balance: {}",*balance.lock().unwrap());

}


pub fn mutex_impl_with_threads() {
    let balance = Arc::new(Mutex::new(10000));

    let b1 = Arc::clone(&balance);

    let b2 = Arc::clone(&balance);

    let thread1 = thread::spawn(move||{
        //mutexGuard
        let mut amount = b1.lock().unwrap();
        *amount += 2000;
    });

    let thread2 = thread::spawn(move||{
       let mut amount = b2.lock().unwrap();
        *amount -= 3000;
    });

    thread1.join().unwrap();
    thread2.join().unwrap();

    println!("Final balance: {}",*balance.lock().unwrap());
}


pub fn parallel_number_processing() {
    let (tx,rx) = mpsc::channel();

    let value = tx.clone();
    let value01 = tx.clone();
    let mut finalsum = 0;
    let thread01 =  thread::spawn(move|| {
        let mut sum = 0;
        for i in 1..=10 {
            sum += i;
        }
        tx.send(sum).unwrap();
        println!("Thread 1 Result = {}",sum);
        
    });

    let thread02 = thread::spawn(move|| {
        let mut  sum = 0;
        for i in 11..=20 {
            sum += i;
        }
        value.send(sum).unwrap();
        println!("Thread 2 Result = {}",sum);
        
    });
    
    let thread03 = thread::spawn(move||{
        let mut sum = 0;
        for i in 21..=30 {
            sum+=i;
        }
        value01.send(sum).unwrap();
        println!("Thread 3 Result = {}",sum);
    
    });
    thread01.join().unwrap();
    thread02.join().unwrap();
    thread03.join().unwrap();
    for reciever in rx {
        finalsum += reciever;
    }
    println!("FinalSum = {}",finalsum);
}