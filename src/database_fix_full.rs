use std::env;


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

//Complete the body of the program here.
#[derive(Debug)]
pub enum PayloadType {
    OutOfBoundsPayload = 0,
    DoubleFreePayload = 1,
    UseAfterFreePayload = 2,
    InvalidPayload = 3,
}

impl From<i32> for PayloadType {
    fn from(value: i32) -> Self {
        match value {
            0 => PayloadType::OutOfBoundsPayload,
            1 => PayloadType::DoubleFreePayload,
            2 => PayloadType::UseAfterFreePayload,
            _ => PayloadType::InvalidPayload, // Default case
        }
    }
}

// copy fns
fn copy_string(dest: &mut[u8], src: &str) {
    let src_bytes = src.as_bytes();
    // set a limit of the copy length, from the src, or capped at dest length -1 for null term
    let copy_length
     = std::cmp::min(src_bytes.len(), dest.len() - 1);
    dest.fill(0); // used to ensure always have proper null term even if smaller src
    dest[..copy_length
    ].copy_from_slice(&src_bytes[..copy_length
        ]);
    //copy 

}
// rust cant directly read byte array as a string
fn byte_to_string(bytes: &[u8]) -> String {
    let mut end = 0;
    while end < bytes.len() && bytes[end] != 0 {
        end += 1;
    }
    String::from_utf8_lossy(&bytes[..end]).to_string()
}
fn init_database() -> UserDatabase {
    let db = UserDatabase {
        users: std::array::from_fn(|_index| None),
        count: 0,
        capacity: MAX_USERS as i32,
    };
    db
}
fn add_user(db: &mut UserDatabase, mut user: UserStruct) { //cannot pass ref for user, cannot put in box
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
        session_token: [0; MAX_SESSION_TOKEN_LEN], //init cuz cant change userstruct
    };
    copy_string(&mut user.email, email);
    copy_string(&mut user.password, password);
    copy_string(&mut user.username, username);
    
    user

}

fn print_database(db: &UserDatabase) {
    for i in 0..(db.count as usize) {
        if let Some(ref user) = db.users[i] {
            let curr_username = byte_to_string(&user.username);
            let curr_email = byte_to_string(&user.email);
            let curr_password = byte_to_string(&user.password);
            println!("User: {username}, ID: {id}, Email:{email}, Inactivity: {inactivity}, Password: {password}",
            email = curr_email, id = user.user_id, username = curr_username, 
            inactivity = user.inactivity_count, password = curr_password);

        }
    }
}

fn find_user_by_username(db: &UserDatabase, username: &str) -> Option<usize> {
    for i in 0..(db.count as usize) {
        if let Some(ref user) = db.users[i] {
            let curr_username = byte_to_string(&user.username);
            if curr_username == username {
                return Some(i);
            }   

        }
       
    }
    None
}

fn find_user_by_id(db: &UserDatabase, user_id: i32) -> Option<usize> {
    for i in 0..(db.count as usize) {
        if let Some(ref user) = db.users[i] {
            if user.user_id == user_id {
                return Some(i);
            }
        }
    }
    None
}

fn update_username(db: &mut UserDatabase, username: &str, new_username: &str) {
    if let Some(index) = find_user_by_username(db, username) {
        if let Some(ref mut user) = db.users[index] {
            copy_string(&mut user.username, new_username);
        }
    }
}

fn user_login(db: &mut UserDatabase, username: &str) {
    if let Some(index) = find_user_by_username(db, username) {
        if let Some(ref mut user) = db.users[index] {
            user.inactivity_count = 0;
        }
    }
}

fn get_password(db: &UserDatabase, username: &str) -> Option<String> {
    if let Some(index) = find_user_by_username(db, username) {
        if let Some(ref user) = db.users[index] {
            return Some(byte_to_string(&user.password));
        }
    }
    None
}

fn update_password(db: &mut UserDatabase, username: &str, password: &str) {
    if let Some(index) = find_user_by_username(db, username) {
        if let Some(ref mut user) = db.users[index] {
            copy_string(&mut user.password, password);
        }
    }
}

fn update_database_daily(db: &mut UserDatabase) {
    for i in 0..(db.count as usize) {
        if let Some(ref mut user) = db.users[i] {
            if user.inactivity_count > INACTIVITY_THRESHOLD {
                // Mark user as inactive instead of freeing (safe approach)
                user.is_active = 0;
                // In C version, this causes double-free vulnerability
                // Here we safely set to None to "free" the user
                db.users[i] = None;
            } else {
                user.inactivity_count += 1;
            }
        }
    }
}



//Complete the body of the program here.

fn main(){
    // println!("Hello, world!"); // Placeholder main function
    let args: Vec<String> = env::args().collect();

    if args.len() < 2{
       println!("Usage: {} <payload_type>\n 0. OUT_OF_BOUNDS_PAYLOAD\n 1. DOUBLE_FREE_PAYLOAD\n 2. USE_AFTER_FREE_PAYLOAD\n",
        args[0]);
        return;
    }
    let payload_number: i32 = args[1].parse().unwrap_or(3); // set default to 0 if invalid
    let payload = PayloadType::from(payload_number
    );
    let payload_name = match payload {
        PayloadType::OutOfBoundsPayload => "OUT_OF_BOUNDS_PAYLOAD",
        PayloadType::DoubleFreePayload => "DOUBLE_FREE_PAYLOAD",
        PayloadType::UseAfterFreePayload => "USE_AFTER_FREE_PAYLOAD",
        PayloadType::InvalidPayload => "INVALID_PAYLOAD"
    };

    println!("Running Test Payload {}\n", &payload_name);

    let mut db = init_database();

    // the 4 users
    let mallory = create_user("Mallory", "mallory@nus.edu.sg", 0, "malloryisnotevil");
    add_user(&mut db, mallory);
    let alice = create_user("Alice", "alice@nus.edu.sg", 1, "aliceinthewonderland");
    add_user(&mut db, alice);
    let bob = create_user("Bob", "bob@nus.edu.sg", 2, "bobthebuilder");
    add_user(&mut db, bob);
    let eve = create_user("Eve", "eve@nus.edu.sg", 3, "eve4ever");
    add_user(&mut db, eve);


    // the payloads
     match payload {
        PayloadType::OutOfBoundsPayload => {
            // outof bounds insert 99 C into mallory
            let long_username = "C".repeat(99);
            update_username(&mut db, "Mallory", &long_username);
        }
        // double free only log in for alice bob, iter twice more than limit
        PayloadType::DoubleFreePayload => {
            for i in 0..=(INACTIVITY_THRESHOLD + 2) {
                println!("----------------------Day {}: User login and database update-----------------------", i + 1);
                user_login(&mut db, "Alice");
                user_login(&mut db, "Bob");
                update_database_daily(&mut db);
                println!();
            }
        }

        PayloadType::UseAfterFreePayload => {
            // login in threshold + 1, add 3 users, then log in mallory and get password ev
            println!("--------------Starting a sprint of the database update and user login-------------");
            for _i in 0..=(INACTIVITY_THRESHOLD + 1) {
                user_login(&mut db, "Alice");
                user_login(&mut db, "Bob");
                update_database_daily(&mut db);
            }
            
            println!("--------------Database update and user login sprint finished----------------------");
            let charlie = create_user("Charlie", "charlie@nus.edu.sg", 3, "charlieandthechocolatefactory");
            add_user(&mut db, charlie);
            
            let bruce = create_user("Bruce", "bruce@nus.edu.sg", 4, "iambatman");
            add_user(&mut db, bruce);
            
            let joker = create_user("Joker", "joker@nus.edu.sg", 5, "whysoserious");
            add_user(&mut db, joker);
            
            println!("Mallory wants to login and update her password");
            update_password(&mut db, "Mallory", "Malloryiswatchingyou");
            
            println!("Eve wants to get her password =>");
            if let Some(password) = get_password(&db, "Eve") {
                println!("Eve's password is: {}", password);
            } else {
                println!("User Eve not found or has been removed");
            }
        }
        PayloadType::InvalidPayload =>{
            println!("Unknown payload type: Self destruction\n");
        }
    }
    println!("==============================Final Database State:===========================================");
    print_database(&db);
    println!("==============================================================================================");
    println!("If this program didn't crash, were you lucky ? Check the logs");
    

}