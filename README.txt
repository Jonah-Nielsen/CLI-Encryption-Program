This is a simple command-line file encryption tool written in Rust using the AES-GCM encryption algorithm. It securely encrypts and decrypts text files using a password-derived key, a randomly generated salt, and a unique nonce.

This program uses aes-gcm for authenticated AES-256-GCM encryption.

Random salt and nonce are generated using the OS cryptographic random number generator (OsRng).

A secure key is derived from the password and salt.

The output file contains the salt, nonce, and encrypted data in sequence.

The same program is used to decrypt by reversing the process.

Arguments:
-e — Encrypt

-d — Decrypt

-i <input file> — Input file path

-o <output file> — Output file path

-p <password> — Password used for encryption/decryption

an example run for encryption would be:
cargo run -- -e -i message.txt -o message.enc -p mysecurepassword

an example run for decryption would be:
cargo run -- -d -i message.enc -o message.txt -p mysecurepassword

The salt and nonce are automatically appended to the front of the encrypted file for use during decryption.

This is intended as a learning project for me and is not really intended to be used in production code.