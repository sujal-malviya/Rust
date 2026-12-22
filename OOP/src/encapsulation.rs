// Your practical exercise
// Extend the BankAccount implementation with a withdraw() method.

// Requirements:
// 1. Accept a withdrawal amount.
// 2. Withdraw only if the amount is greater than zero.
// 3. Withdraw only if sufficient balance is available.
// 4. Otherwise, print an appropriate message.
// 5. Keep the balance private.


pub struct BankAccount {
     balance:f64,
}


impl BankAccount {
    pub fn new(initial_balance:f64)->Self {
        Self {
            balance:initial_balance,
        }
    }

    pub fn deposit(&mut self,amount:f64) {
        if amount >0.0 {
            self.balance += amount;
        }
    } 

    pub fn get_balance(&self) ->f64{
        self.balance
    }

    pub fn withdraw(&mut self, amount:f64) -> bool{
        if amount <= self.balance && amount>0.0 {
            self.balance -= amount;
            true
        } else {
            false
        }
    }
}