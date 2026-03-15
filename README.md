# Soroban Project

## Project Structure

# CardDrawer – Soroban Smart Contract

## Project Description

CardDrawer is a decentralized smart contract built on the **Stellar Soroban platform** that simulates drawing cards from a deck. The contract allows users to randomly draw cards in a transparent and verifiable way using blockchain logic.

The goal of this project is to demonstrate how **Soroban smart contracts** can be used to build simple on-chain gaming mechanics and randomness-based applications.

---

## What It Does

CardDrawer enables users to interact with a smart contract that behaves like a card deck.

Users can:

* Draw a random card from the deck
* Ensure fairness and transparency through on-chain execution
* Use the card draw logic for games, lotteries, or NFT-based utilities

Each draw is handled by the Soroban contract, ensuring that results are deterministic and verifiable on the Stellar network.

---

## Features

* ♠️ **Random Card Drawing** – Users can draw cards from a virtual deck.
* 🔗 **On-Chain Execution** – All logic runs inside a Soroban smart contract.
* ⚡ **Fast & Low Cost** – Powered by the Stellar network.
* 🎮 **Game Ready** – Can be integrated into games, lotteries, or reward systems.
* 📜 **Transparent Results** – Every card draw is verifiable on the blockchain.

---

## Deployed Smart Contract

Deployed Smart Contract Link: https://stellar.expert/explorer/testnet/tx/b21e6c7726e524e477cbf9065f86c4bf2069b1d9ee8faa051b79a86183d11b82

![CardDrawer Screenshot](Screenshot%202026-03-15%20at%2012.48.51.png)

---

## Tech Stack

* **Stellar Soroban**
* **Rust**
* **Soroban SDK**

---

## Future Improvements

* Multi-player card games
* Deck shuffling algorithms
* NFT-based cards
* Leaderboards and rewards

---

## License

MIT License


- New Soroban contracts can be put in `contracts`, each in their own directory. There is already a `hello_world` contract in there to get you started.
- If you initialized this project with any other example contracts via `--with-example`, those contracts will be in the `contracts` directory as well.
- Contracts should have their own `Cargo.toml` files that rely on the top-level `Cargo.toml` workspace for their dependencies.
- Frontend libraries can be added to the top-level directory as well. If you initialized this project with a frontend template via `--frontend-template` you will have those files already included.
