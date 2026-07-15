// References and Borrowing
// Safety and Performance
// Borrowing and reformances are powerfullconcepts

// Understanding References
// References: Enable you to borrow Values without taking ownership.
// Immutable Reference.
// Mutable Reference.
// Create Reference by add "&"
fn main(){
    let mut account: BankAccount = BankAccount {
        owner: "Kuba".to_string(),
        balance: 167.67, 
    };
    //Immutable borrow to check the balance
    account.check_balance();

    // Mutable borrow to withdraw money
    account.withdraw(67.7);
    
    //Immutable borrow to check the balance
    account.check_balance();

}
struct BankAccount {
    owner: String,
    balance: f64
}

impl BankAccount{
    fn withdraw(&mut self, amount: f64){
        println!("withdrawing {} from account ownde by {}",amount, self.owner);
        self.balance -= amount;
    }

    fn check_balance(&self){
        println!("Account owned by {} has a balance of {}", self.owner, self.balance);
    }
}