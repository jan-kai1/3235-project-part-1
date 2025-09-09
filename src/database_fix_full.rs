//====================================Dont change these definitions==========================
const MAX_USERS: usize = 100;
const MAX_NAME_LEN: usize = 50;
const MAX_EMAIL_LEN: usize = 50;
const MAX_PASSWORD_LENGTH: usize = 100;
const INACTIVITY_THRESHOLD: i32 = 5;
const MAX_SESSION_TOKEN_LEN: usize = 32;

#[derive(Debug, Clone)]
pub struct UserStruct {
    pub password: [u8; MAX_PASSWORD_LENGTH],
    pub username: [u8; MAX_NAME_LEN],
    pub user_id: i32,
    pub email: [u8; MAX_EMAIL_LEN],
    pub inactivity_count: i32,
    pub is_active: i32,
    pub session_token: [u8; MAX_SESSION_TOKEN_LEN],
}

#[derive(Debug)]
pub struct UserDatabase {
    pub users: [Option<Box<UserStruct>>; MAX_USERS],
    pub count: i32,
    pub capacity: i32,
}
//====================================End of Definitions=======================================

fn init_database() -> UserDatabase {
    let db = UserDatabase {
        users: std::array::from_fn(|index| None),
        count: 0,
        capacity: MAX_USERS as i32,
    }
    db
}
fn add_user(db: &mut UserDatabase, mut user: Userstruct) { //cannot pass ref for user, cannot put in box
    // if (db.count as usize) >= MAX_USERS {
    //     return
    // }
    user.user_id = db.count;
    db.users[db.count as usize] = Some(Box::new(user));
    db.count += 1;
}
fn create_user(username: &str, email: &str, user_id: i32, password: &str) -> UserStruct {
    let mut user = UserStruct {
        password: [0; MAX_PASSWORD_LENGTH],
        username: [0; MAX_NAME_LEN],
        user_id,
        email: [0; MAX_EMAIL_LEN],
        inactivity_count: 0,
        is_active: 1,
        // session_token: [0; MAX_SESSION_TOKEN_LEN],
    };
    copy_string_safe(&mut user.username, username);
    copy_string_safe(&mut user.email, email);
    copy_string_safe(&mut user.password, password);
    
    user

}
//Complete the body of the program here.

fn main(){
    println!("Hello, world!"); // Placeholder main function
}