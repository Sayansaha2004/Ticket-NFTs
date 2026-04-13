# 🎟️ Ticket NFT Smart Contract (Soroban - Stellar)

## 📌 Project Description

This project is a basic implementation of a **Ticket NFT system** built using Soroban smart contracts on the Stellar blockchain. It allows event organizers to mint unique digital tickets as NFTs, enabling secure ownership and transfer on-chain.

<img width="1785" height="845" alt="Screenshot 2026-04-13 142835" src="https://github.com/user-attachments/assets/fd9f268f-ed67-429f-8a0d-8b8ed0f697ad" />

---

## 🚀 What it does

* Creates unique NFT-based tickets for events
* Stores ticket ownership securely on the Stellar blockchain
* Allows users to transfer tickets between wallets
* Links each ticket to a specific event

---

## ✨ Features

* 🎫 Mint unique tickets as NFTs
* 🔐 Secure ownership verification
* 🔁 Peer-to-peer ticket transfer
* 📅 Event association for each ticket
* ⚡ Lightweight and efficient smart contract

---

## 🔗 Deployed Smart Contract

**Contract Address:**
`CA74BLKADBGIBZYUTSRD27EOWUSKLKN2VTKLIVGMACHBWNW4LDAJDQP3`
https://stellar.expert/explorer/testnet/contract/CA74BLKADBGIBZYUTSRD27EOWUSKLKN2VTKLIVGMACHBWNW4LDAJDQP3

You can interact with this contract using Soroban CLI or integrate it into your frontend application.

---

## 🛠️ Tech Stack

* **Soroban SDK (Rust)**
* **Stellar Blockchain**

---

## 📦 Functions Overview

### `mint_ticket(owner, ticket_id, event_name)`

Creates a new ticket NFT and assigns it to an owner.

### `get_owner(ticket_id)`

Returns the wallet address of the ticket owner.

### `transfer(from, to, ticket_id)`

Transfers ticket ownership from one user to another.

### `get_event(ticket_id)`

Fetches the event associated with a specific ticket.

---

## 📈 Future Improvements

* Add detailed metadata (seat number, venue, date)
* Implement ticket burning functionality
* Add resale marketplace support
* Prevent duplicate ticket IDs globally
* Build a frontend UI (React / Next.js)

---

## 👨‍💻 Author

Sayan Saha

---
