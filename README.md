# 🍓 Rust Fruit Guessing Game

This is a small command-line project I built while learning **Rust**.
The program randomly selects a fruit from a list and asks the user to guess which fruit was chosen.

This project helped me practice core Rust concepts like arrays, functions, random number generation, and reading user input.

---

# 🚀 How It Works

1. The program stores a list of fruits in an array.
2. A random index is generated using the `rand` crate.
3. The user is asked to guess the fruit.
4. The input is compared with the correct answer.
5. The program prints whether the guess is correct.

---

# 🛠 Technologies Used

* **Rust**
* **rand crate**
* Rust standard library (`std::io`)

---

# ▶️ Running the Program

Clone the repository:

```bash
git clone https://github.com/yourusername/rust-fruit-guessing-game.git
```

Move into the project directory:

```bash
cd rust-fruit-guessing-game
```

Run the program:

```bash
cargo run
```

Example output:

```
Guess the fruit:
apple
Wrong
Correct answer is: mango
```

---

# 📂 Project Structure

```
guessing_game
│
├── src
│   └── main.rs
│
├── Cargo.toml
└── README.md
```

---

# 📚 Rust Concepts Practiced

While learning Rust and building this project I studied:

### Rust Basics

* Rust installation and setup
* Writing the first Rust program
* Variables and mutability
* Data types (integers, floats, bool, char)

### Memory and Ownership

* Stack vs Heap
* Ownership rules
* Borrowing and references
* Mutable references
* Avoiding dangling references

### Core Programming Concepts

* Functions
* Arrays
* Vectors
* Type inference
* Shadowing
* Conditional statements (`if/else`)
* Loops
* Pattern matching with `match`

### Input/Output

* Reading user input using `std::io`

---

# 🎯 Purpose

This project is part of my journey learning **Rust programming**.

I am currently exploring Rust fundamentals and building small projects to better understand the language.

---

# 🔮 Future Improvements

Possible improvements to this project:

* Allow multiple guesses
* Add a score system
* Increase the number of fruits
* Add difficulty levels
* Convert the game into a more interactive CLI program
