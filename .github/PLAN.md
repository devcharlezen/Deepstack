# Deepstack: learning systems programming by building an engine in Rust


## What we are building

An engine that other developers put inside their applications, built on one rule: **if it is on your screen, it is safe.**

Today, work is safe only after you press save, or after an autosave that runs every so often. If the power cuts before that, the work is gone. This engine removes that gap. The moment a person makes a change, even one typed letter, the engine does three things side by side, and none of them waits for the others:

1. **It shows the change** on the screen at once.
2. **It writes the change to the device’s own disk**, so a power cut on that device loses nothing.
3. **It sends the change, locked, to other devices** over its own delivery protocol, and those devices write it to their disks too.

So if your device dies in the middle of your work, the work is already held by the others. When you come back, on the same device or a new one, you get it back exactly as it was. The helper devices store your data but cannot read it: every change is locked with a key only you hold before it leaves your device. Someone who breaks into a helper sees only scrambled bytes.

It also works with no connection. The device keeps saving locally, and when the link returns the devices exchange what each one missed.

This is not a user application. It is the engine underneath one. A developer building a sales app, a payment agent app, a clinic records app, an editor or a game sits on top of it and gets all of the above without building it.

### What is new here, and what is not

Engines that work offline and sync later exist: CouchDB, Realm and Firebase do it. This project does not claim the idea is new. Its aim is deep skill first. Its one real improvement on existing systems is the delivery protocol: ordinary TCP makes every piece wait when one piece is lost, and this engine’s protocol does not, so a bad network delays only the piece that was lost.

One limit no design can remove: a signal takes time to travel. For a brief moment, a change is on the screen and on your own disk but not yet confirmed by a helper. The local write covers a power cut. Only the loss of the whole device in that instant can lose that last change.

### Every layer is written by hand

| Layer | What most software borrows | What this project builds |
| --- | --- | --- |
| Delivery | The operating system’s TCP | Its own protocol, where one lost piece does not block the rest |
| Many connections | An async library | Its own async runtime |
| Privacy | A TLS library | Its own end-to-end encrypted channel, on tested cryptography |
| Saving data | A database | Its own storage engine with transactions |
| Memory | The system allocator | Its own allocator |
| Threads | Standard locks and channels | Its own locks, channels and thread pool |
| Many devices | A sync or replication library | Its own agreement, catching up and merging |

### The five hard problems, and how each is solved

| Problem | How the engine solves it | Where you build it |
| --- | --- | --- |
| Sending every change costs data and battery | Send only what changed, never the whole record. Group changes into small batches a few times a second, and compress them | Stages 3, 13 |
| Forcing every change to disk is slow | Write changes one after another at the end of a file, and let one disk sync cover a whole group of them | Stage 14 |
| Two devices change the same thing while apart | Give every change an identity and an order. Use merge rules that give every device the same result whatever order the changes arrive in. Where no rule can decide, keep both versions and never drop one silently | Stage 24 |
| The owner loses the key | A recovery phrase the owner writes down, a copy of the key on a second device they own, and optionally the key split among trusted devices so that several together can restore it | Stage 12 |
| The engine’s own protocol is hard to build, and some networks block anything that is not TCP | Build it on UDP, prove it on the bad-road tester at every step, and fall back to ordinary TCP automatically where UDP is blocked | Stages 8 to 10 |

## The project

This project starts as an information delivery system between two machines and grows, layer by layer, into the data store described above. It carries data of any kind, whether text, numbers or files, from one device to another, and guarantees that what arrives is exactly what was sent: complete, in the right order, and delivered once.

It is not a chat application. It is the mechanism that lets two non-living things communicate. A phone, a laptop or a server cannot see, hear or ask “did you get that?”. Everything one machine knows about another comes through signals that fade, get lost and arrive shuffled. This project is the set of rules, and the working code, that turns that unreliable signal into communication a machine can depend on.

The first phase has two parts:

1. **Communication between programs.** Using the TCP that already exists inside the operating system, you build a server and clients that connect, exchange data, agree on where one message ends and the next begins, and serve many connections at the same time.
2. **Reliable delivery itself.** You set that TCP aside and write your own on top of a channel that guarantees nothing: opening a connection, numbering every piece of data, confirming what arrived, timing out, resending what was lost, and controlling how fast the sender may go.

The project runs in 25 stages across five phases, about one year of steady work, written in Rust, and you write every line yourself. Each stage is a list of small steps in order. A step states what to do and what to research, never the syntax. The four phases after that go deeper and wider: real network packets and security, saving data to disk so it survives a crash, the inside of the operating system, and finally several machines agreeing with each other. By the end you will have worked in every main area of systems programming: networking, concurrency, memory, storage and the operating system.

## The problem

You are sitting outside in Lagos. Your friend is in the United Kingdom. You type “hello” and press send.

Inside your phone there is a small device called an antenna. It takes your message, turns it into a wave, and sends it out into the air. That wave reaches a mast, then travels through cables, under the sea, and through many machines, until it reaches your friend’s phone.

Your message does not travel as one whole thing. It is cut into small pieces, and each piece makes the trip separately. To keep the story simple, imagine each letter is its own piece: H, e, l, l, o. Five pieces leave your phone.

Now the trouble starts, because the road is not kind.

**A piece can go missing.** A wave gets weaker the further it travels, and walls and other signals disturb it. The wave carrying the “o” can become so weak that it never arrives. The machines along the way can also be so busy that they throw a piece away. Your friend receives “hell”. Nobody tells you, and nobody tells them.

**The pieces can arrive in the wrong order.** Each piece may take a different path, and some paths are slower. The “e” can arrive first and the “H” last. All five letters are there, but your friend receives “elloH”.

**A piece can arrive twice.** Your friend receives “helllo”.

**You can send faster than your friend’s phone can take.** A phone has only a small space to hold pieces that have arrived but are not yet used. If you keep sending faster and faster, that space fills up and the new pieces are dropped. A crowded road does the same: the more everyone pushes, the more is lost.

So a message that left as “hello” can arrive broken, shuffled, doubled or cut short. If nothing fixed this, no message, payment or web page could be trusted, and every app would have to solve all of it by itself.

## The solution: TCP

TCP is the set of rules that fixes every one of those problems. Your phone and your friend’s phone each hold their own copy of the same rules, inside the operating system. Nothing sits in the middle. The two copies talk by passing small notes along the same road the message uses, and between them they catch each piece as it arrives, put the pieces back in order, ask again for anything missing, and tell the sender when to slow down.

| Rule | What the copies do | What it fixes |
| --- | --- | --- |
| Connect first | Three notes: “can we talk?”, “yes, ready”, “starting” | Both sides are ready before data moves |
| Number every piece | Each piece carries its position | Out-of-order and duplicate pieces |
| Confirm and resend | Receiver replies “got it”. Sender runs a clock and resends when no reply comes | Lost pieces |
| Hold until whole | Receiver keeps later pieces on its shelf until the gap is filled | The app never sees a message with a hole |
| Slow down | Receiver says how much room it has. Sender eases off when the road is busy | A fast sender drowning a slow receiver |

One thing TCP does not do: it does not know where a message ends. It delivers a stream of bytes. “hello” then “world” can arrive as “hellowor” and “ld”. Cutting the stream back into messages is your job, and stage 3 is about that.

## How we work

You write all the code. Claude explains, checks and answers questions, and writes no code in your project.

1. Take the next unticked step in the current stage.
2. Research it (Google, the Rust docs, any chat tool) and write it yourself.
3. Commit and push to GitHub. One step, one push, with the step number in the commit message, for example `1.3 open a listener`.
4. Claude checks that push against the step. It reads the code, builds it and runs it.
5. If it passes, the step is ticked in this document. If not, you get an explanation of what is wrong, not the fix.

### How the checking is triggered

| Way | What happens | What it needs |
| --- | --- | --- |
| Ask in chat (works today) | You push, then write “check 1.3”. Claude pulls the repo on this Mac and checks it | The repo name |
| Automatic on every push | A GitHub Action starts Claude on each push. The result appears on the commit in GitHub | The Claude GitHub app installed on the repo, which only you can approve |

Neither is set up yet. Both start from the same thing: a GitHub repo for this project.

## The nine stages

Each stage gets its own step-by-step list when you reach it. Stage 1 is below.

| Stage | You build | You learn | Done when |
| --- | --- | --- | --- |
| 1. Echo | A server that sends back what it receives, and a client | Sockets, ports, reading and writing bytes | You send “hello” and get “hello” back |
| 2. See the problem | Nothing new. Send messages fast and print each read | Why TCP is a stream, what a buffer is | You have seen “helloworld” arrive glued together |
| 3. Framing | A rule for where a message ends | Length prefixes, partial reads, byte order | 1,000 fast messages arrive separate and whole |
| 4. Many people | Many clients at once, messages go to everyone | Threads, shared data, channels | Three terminals can chat |
| 5. A real chat | Names, private messages, dead-connection cleanup | Timeouts, heartbeats, connection state | The server notices a client whose network died |
| 6. Thousands | The same chat on one thread | Async Rust, tokio, backpressure | It works with no thread per person |
| 7. Load | A program that opens 10,000 connections | Limits, memory per connection, measuring | You know what breaks first, and why |
| 8. Your own TCP | Reliable delivery on top of UDP | Handshake, numbering, confirm, clock, resend | “hello” crosses using only your rules |
| 9. A bad road | A fake network that drops, delays and reorders | Loss, congestion control | With 20% of pieces dropped, the message still arrives whole |

## The full year: five phases

Stages 1 to 9 above are phase 1. Four more phases follow, and each later phase builds on what you wrote before it.

| Phase | Stages | Area | What you build | Rough time |
| --- | --- | --- | --- | --- |
| 1. Reliable delivery | 1 to 9 | Networking, concurrency | A message server, then your own TCP | 2 to 3 months |
| 2. Deeper networking | 10 to 13 | Networking, operating system | Real TCP packets, your own async runtime, an encrypted channel, a fast path | 2 to 3 months |
| 3. Storage | 14 to 18 | Storage, memory | A storage engine that survives a crash, then a database server | 3 months |
| 4. The operating system | 19 to 22 | Operating system, memory | A memory allocator, a shell, your own locks, a small kernel | 3 months |
| 5. Many machines | 23 to 25 | Distributed systems | Your database copied across three machines that stay in agreement | 1 to 2 months |

What a year of this gives you: real, built experience in all five areas, and a portfolio very few engineers have. What it does not give you: expert level in every area. Expert comes from years of doing this work on real systems. This is the foundation that gets you into that work.

## Stage 1: make two programs talk over TCP

The goal: a server waits, a client connects and sends “hello”, and “hello” comes back. Use only the Rust standard library (`std`). Push after every step.

### Part A: the server

- [x] 1.1 Create a GitHub repo for the project and a new Rust project for the server inside it. Run it once as it is.
- [ ] 1.2 In the main function, open a listener on this computer at a port you choose, for example 7000. Print a line saying the server is listening. Search: “rust TcpListener bind”.
- [ ] 1.3 Accept one connection and print “someone connected”. Search: “rust TcpListener accept”.
- [ ] 1.4 Test it with no client of your own: connect with the `nc` tool. Search: “nc connect to localhost port”.
- [ ] 1.5 Read what the visitor sends into a small buffer. Print how many bytes arrived and what they were. Search: “rust TcpStream read buffer”.
- [ ] 1.6 Send the same bytes back. Test with `nc`: type “hello”, it comes back. Search: “rust TcpStream write\_all”.
- [ ] 1.7 Keep reading and replying until the visitor leaves. Search: “rust read returns 0 bytes”.
- [ ] 1.8 When one visitor leaves, wait for the next one. The server must not exit. Search: “rust TcpListener incoming”.

### Part B: the client

- [ ] 1.9 Create a second Rust program for the client in the same repo.
- [ ] 1.10 Connect to the server’s address and port. Search: “rust TcpStream connect”.
- [ ] 1.11 Send the word “hello”.
- [ ] 1.12 Read the reply and print it.

### Part C: the final test

- [ ] 1.13 Start the server in one terminal. Run the client in another. It prints “hello”.
- [ ] 1.14 Run the client a second time without restarting the server. It still works.

### Questions to answer before stage 1 is done

1. What happens if you run the client while the server is off?
2. What happens if you start the server twice?
3. What does a read of 0 bytes mean?
4. What is the port number for?

## Stage 2: see the problem

The goal: prove to yourself that TCP delivers a stream of bytes, not separate messages. You write very little new code. You observe.

### Part A: make it visible

- [ ] 2.1 In the server, print every read on its own line: how many bytes, and the bytes as text.
- [ ] 2.2 Change the client to send “hello” and then “world” as two separate writes, one straight after the other.
- [ ] 2.3 Run it 20 times. Write down each different result you see on the server.

### Part B: push harder

- [ ] 2.4 Make the client send 1,000 short messages in a loop with no pause. Search: “rust for loop range”.
- [ ] 2.5 Count on the server how many reads it took to receive them all. It will not be 1,000.
- [ ] 2.6 Shrink the server’s buffer to 4 bytes and run again. Watch one message get cut across several reads.
- [ ] 2.7 Put a short sleep between the client’s writes and run again. Note what changes. Search: “rust thread sleep”.

### Part C: write down what you learned

- [ ] 2.8 Add a notes file to the repo with your answers to the questions below, in your own words.

### Questions to answer before stage 2 is done

1. Why did two writes sometimes arrive as one read?
2. Why did one write sometimes arrive as several reads?
3. Did any byte go missing or arrive out of order?
4. What does the receiver need to know that TCP does not tell it?

## Stage 3: framing

The goal: your own rule for where one message ends and the next begins, so 1,000 fast messages arrive as 1,000 separate, whole messages.

### Part A: design the rule on paper

- [ ] 3.1 Research the two common ways to mark message boundaries: a delimiter and a length prefix. Search: “message framing tcp length prefix vs delimiter”.
- [ ] 3.2 Write your rule in the notes file: every message starts with 4 bytes that hold its length, then the message bytes.
- [ ] 3.3 Decide the byte order of the length and the largest message you will accept. Search: “big endian vs little endian network byte order”.

### Part B: the sender

- [ ] 3.4 Write a function that takes a message and produces the framed bytes: length first, then the message. Search: “rust u32 to\_be\_bytes”.
- [ ] 3.5 Change the client to send every message through that function.

### Part C: the receiver

- [ ] 3.6 Give each connection a growing buffer that keeps bytes between reads. Search: “rust Vec u8 extend\_from\_slice”.
- [ ] 3.7 After every read, check whether the buffer holds a full length. If not, wait for more.
- [ ] 3.8 Check whether the buffer holds the full message. If not, wait for more.
- [ ] 3.9 When a full message is there, take it out of the buffer and keep what is left. Search: “rust Vec drain”.
- [ ] 3.10 Loop: one read can contain several full messages. Take them all out.
- [ ] 3.11 Refuse a message whose length is above your limit, and close that connection.

### Part D: test

- [ ] 3.12 Send 1,000 messages with no pause. The server must print exactly 1,000, each whole.
- [ ] 3.13 Run the same test with the server’s read buffer at 4 bytes. Same result.
- [ ] 3.14 Send a message of 100,000 bytes. It arrives whole.
- [ ] 3.15 Write automatic tests for the framing function and the receiver’s buffer. Search: “rust unit tests cargo test”.

### Questions to answer before stage 3 is done

1. Why keep leftover bytes instead of throwing them away?
2. What would happen with no limit on message length?
3. What does a delimiter rule do badly that a length prefix does well?

## Stage 4: many connections at once

The goal: several clients stay connected at the same time, and what one sends, all the others receive.

### Part A: see the limit

- [ ] 4.1 Connect two clients to your stage 3 server at once. Note that the second one gets no service until the first leaves, and work out why.

### Part B: one thread per connection

- [ ] 4.2 Handle each accepted connection in its own thread. Search: “rust thread spawn move”.
- [ ] 4.3 Test: two clients connected together both get their echoes.

### Part C: shared state

- [ ] 4.4 Give every connection an id number.
- [ ] 4.5 Keep one list of all live connections that every thread can reach. Search: “rust Arc Mutex HashMap”.
- [ ] 4.6 Add a connection to the list when it arrives and remove it when it leaves.
- [ ] 4.7 When a message arrives from one connection, send it to every other connection in the list. Search: “rust TcpStream try\_clone”.

### Part D: the client listens and types at the same time

- [ ] 4.8 Make the client read lines from the keyboard and send each one. Search: “rust read line from stdin”.
- [ ] 4.9 Make the client print incoming messages while it waits for the keyboard. It needs a second thread.

### Part E: test

- [ ] 4.10 Open three terminals. A line typed in one appears in the other two.
- [ ] 4.11 Close one client. The other two keep working and the server does not crash.
- [ ] 4.12 Replace the shared list with a channel that carries messages to one broadcasting thread, and compare the two designs in your notes. Search: “rust mpsc channel”.

### Questions to answer before stage 4 is done

1. Why does Rust refuse to let two threads share the list without Arc and Mutex?
2. What is a deadlock, and where could one happen in your code?
3. What does one slow client do to everyone else in your design?

## Stage 5: a protocol with rules

The goal: connections have names, messages have types, and the server notices and removes a connection that died without saying goodbye.

### Part A: message types

- [ ] 5.1 Design the message types on paper: join with a name, message to all, message to one name, leave, ping, pong, error.
- [ ] 5.2 Decide how a type is written inside a frame, for example one byte for the type and the rest for the content. Record it in the notes file.
- [ ] 5.3 Write the code that turns each type into bytes and back. Search: “rust enum match”.
- [ ] 5.4 Write automatic tests: every type survives a round trip to bytes and back.

### Part B: names and private messages

- [ ] 5.5 The first message from a connection must be a join with a name. Refuse anything else.
- [ ] 5.6 Refuse a name that is already in use, with an error message.
- [ ] 5.7 Tell everyone when someone joins and when someone leaves.
- [ ] 5.8 Deliver a private message only to the named connection. Send an error back if the name is unknown.

### Part C: dead connections

- [ ] 5.9 Research how a server learns that a client is gone when the network dies silently. Search: “tcp half open connection heartbeat”.
- [ ] 5.10 Make the server send a ping to each connection every few seconds, and the client answer with a pong.
- [ ] 5.11 Remove a connection that has not answered within your time limit. Search: “rust TcpStream set\_read\_timeout”.
- [ ] 5.12 Handle a clean leave: the client says leave, and the server closes its side.

### Part D: test

- [ ] 5.13 Two clients with the same name: the second is refused.
- [ ] 5.14 A private message reaches only its target.
- [ ] 5.15 Kill a client with a force quit. The server removes it within the time limit and tells the others.
- [ ] 5.16 Send bytes that follow no rule at all, using `nc`. The server closes that connection and keeps running.

### Questions to answer before stage 5 is done

1. Why can the server not rely on TCP alone to tell it a client is gone?
2. What should happen to a message addressed to someone who left a moment ago?
3. Why must the server never trust what a client sends?

## Stage 6: thousands of connections

The goal: the same server, serving thousands of connections without one thread each.

### Part A: understand why

- [ ] 6.1 Research what a thread costs and why 10,000 threads is a problem. Search: “thread per connection vs async c10k problem”.
- [ ] 6.2 Research what “blocking” means and what async and await do in Rust. Write it in your notes in your own words. Search: “rust async await explained”.

### Part B: rebuild the base

- [ ] 6.3 Create a new program in the repo for the async server and add the tokio library. Search: “tokio tutorial”.
- [ ] 6.4 Rebuild the echo server from stage 1 with tokio’s listener. Search: “tokio TcpListener”.
- [ ] 6.5 Handle each connection in a task instead of a thread. Search: “tokio spawn”.
- [ ] 6.6 Move your stage 3 framing across so it reads from an async connection. Search: “tokio AsyncReadExt read\_buf”.

### Part C: rebuild the rest

- [ ] 6.7 Rebuild sending to everyone using an async channel. Search: “tokio broadcast channel”.
- [ ] 6.8 Make each connection wait for two things at once: bytes from the network, and messages to send out. Search: “tokio select”.
- [ ] 6.9 Bring back names, private messages, ping and pong, and the time limit. Search: “tokio time timeout”.

### Part D: slow receivers

- [ ] 6.10 Research backpressure: what should happen when one receiver reads slower than messages arrive. Search: “backpressure bounded channel”.
- [ ] 6.11 Give each connection a queue with a fixed size, and choose what happens when it is full: drop the message or drop the connection. Record your choice and your reason.

### Part E: test

- [ ] 6.12 Every stage 5 test still passes against the async server.
- [ ] 6.13 One client that never reads does not slow down the others.

### Questions to answer before stage 6 is done

1. What is the difference between a thread and a task?
2. What happens if you run slow, blocking code inside a task?
3. Why does a queue with no size limit hide a problem instead of solving it?

## Stage 7: load

The goal: know, with numbers, how many connections your server holds and what breaks first.

### Part A: the load tool

- [ ] 7.1 Create a new program that opens N connections, where N comes from the command line. Search: “rust command line arguments”.
- [ ] 7.2 Make each connection join with its own name and send a message every few seconds.
- [ ] 7.3 Print results every second: connections open, messages sent, messages received, errors.

### Part B: find the limits

- [ ] 7.4 Run with 100, then 1,000, then 10,000 connections. Record where it first fails and the exact error.
- [ ] 7.5 Research the limit on open files on your computer and raise it. Search: “too many open files ulimit macos”.
- [ ] 7.6 Measure the server’s memory at each level and work out the memory per connection.
- [ ] 7.7 Measure delay: the time from one client sending to another receiving. Record the typical delay and the worst delay.

### Part C: fix the worst thing

- [ ] 7.8 Find where the server spends its time. Search: “rust profiling flamegraph”.
- [ ] 7.9 Fix the single biggest cost you found, then measure again.
- [ ] 7.10 Add 100 clients that never read, and confirm the rest are unaffected.

### Part D: report

- [ ] 7.11 Write a results page in the repo: a table of connections against memory and delay, what broke first, what you changed, and the before and after numbers.

### Questions to answer before stage 7 is done

1. What ran out first: files, memory, or processor time?
2. Why is the worst delay more useful to know than the average?
3. What would you change to hold ten times more connections?

## Stage 8: your own TCP

The goal: reliable delivery that you wrote, on top of UDP, which guarantees nothing. “hello” crosses from one program to another using only your rules.

### Part A: the bare channel

- [ ] 8.1 Research UDP and how it differs from TCP. Search: “udp vs tcp”.
- [ ] 8.2 Write two programs that send one UDP packet from one to the other and print it. Search: “rust UdpSocket send\_to recv\_from”.

### Part B: design your packet

- [ ] 8.3 Design a packet header on paper: packet type, sequence number, acknowledgement number, data length. Record it in the notes file.
- [ ] 8.4 Write the code that turns a packet into bytes and back, with automatic tests.

### Part C: opening and closing

- [ ] 8.5 Build the three-note opening: the sender asks, the receiver agrees, the sender confirms. Search: “tcp three way handshake syn ack”.
- [ ] 8.6 Make each side track its state: closed, opening, open, closing. Search: “tcp state machine”.
- [ ] 8.7 Build a clean close that both sides agree on.

### Part D: reliable sending, one piece at a time

- [ ] 8.8 Cut the data into pieces and give each piece a sequence number.
- [ ] 8.9 Make the receiver answer every piece with an acknowledgement.
- [ ] 8.10 Make the sender start a clock for each piece and send it again if no acknowledgement comes in time. Search: “stop and wait arq retransmission timeout”.
- [ ] 8.11 Make the receiver ignore a piece it already has, but still acknowledge it.
- [ ] 8.12 Make the receiver hold a piece that arrives early and hand data upward only in order.

### Part E: many pieces in flight

- [ ] 8.13 Let the sender have several unconfirmed pieces travelling at once. Search: “sliding window protocol”.
- [ ] 8.14 Use one acknowledgement to confirm everything up to a number. Search: “cumulative acknowledgement”.
- [ ] 8.15 Make the receiver report how much room it has, and make the sender respect it. Search: “tcp flow control receive window”.

### Part F: test

- [ ] 8.16 Send “hello” across. It arrives.
- [ ] 8.17 Send a 1 MB file across. The received file is identical to the original. Search: “compare file checksum sha256”.
- [ ] 8.18 Give your code a simple interface with four calls: connect, send, receive, close.

### Questions to answer before stage 8 is done

1. Why three notes to open a connection, and not two?
2. How long should the clock wait before resending, and what goes wrong if it is too short or too long?
3. The acknowledgement itself can be lost. What happens then in your design?

## Stage 9: a bad road

The goal: prove your stage 8 protocol delivers every byte, in order, when the network is hostile.

### Part A: build the bad road

- [ ] 9.1 Write a program that sits between your sender and receiver and forwards every packet both ways.
- [ ] 9.2 Make it drop a chosen percentage of packets at random. Search: “rust rand crate random number”.
- [ ] 9.3 Make it delay packets by a random time.
- [ ] 9.4 Make it reorder packets and send some twice.
- [ ] 9.5 Make each of those four settings controllable from the command line.

### Part B: survive it

- [ ] 9.6 Send the 1 MB file through 5%, 20% and 40% loss. The file must arrive identical every time. Fix every failure you find.
- [ ] 9.7 Do the same with reordering and duplicates switched on.
- [ ] 9.8 Make the resend clock adapt by measuring how long acknowledgements really take. Search: “tcp rto round trip time estimation”.
- [ ] 9.9 Resend early when the same acknowledgement arrives three times. Search: “tcp fast retransmit duplicate ack”.

### Part C: be a good neighbour

- [ ] 9.10 Research why a sender must slow down when packets are lost. Search: “tcp congestion control slow start aimd”.
- [ ] 9.11 Add a congestion window: start small, grow while acknowledgements arrive, cut back when a packet is lost.
- [ ] 9.12 Record the window size over time during a transfer and draw it as a graph.

### Part D: put it all together

- [ ] 9.13 Run your stage 5 server and clients on your own protocol instead of the operating system’s TCP.
- [ ] 9.14 Write the final report: what you built, how it behaves at each loss level, and what you would do next.

### Part E: one lost piece must not block the rest

- [ ] 9.15 Research why one lost packet in TCP delays everything behind it. Search: “head of line blocking tcp quic streams”.
- [ ] 9.16 Let your protocol carry several independent streams in one connection, each with its own numbering.
- [ ] 9.17 Test: drop packets on one stream and show the other streams are not delayed.
- [ ] 9.18 Detect a network that blocks UDP and fall back to ordinary TCP automatically.

### Questions to answer before stage 9 is done

1. Why does sending faster make a crowded network slower for everyone?
2. How does a sender tell a lost packet from a late one?
3. What does your protocol still lack compared with real TCP?

# Phase 2: deeper networking

## Stage 10: real packets

The goal: your own TCP speaks the real TCP format, so ordinary tools like `nc` and `curl` can connect to it.

- [ ] 10.1 Capture real traffic and read it packet by packet. Search: “wireshark tcp handshake capture”.
- [ ] 10.2 Study the real IP header and TCP header, field by field, and draw both in your notes. Search: “ipv4 header format”, “tcp header format”.
- [ ] 10.3 Write code that turns raw bytes into an IP header and a TCP header and back, with automatic tests against bytes you captured.
- [ ] 10.4 Implement the checksum for both headers. Search: “internet checksum algorithm”.
- [ ] 10.5 Research a TUN device: a virtual network card your program reads packets from. Do this stage on Linux, in a virtual machine if needed. Search: “linux tun device rust”.
- [ ] 10.6 Read raw IP packets from the TUN device and print what arrives when you ping it.
- [ ] 10.7 Answer a real connection request with the correct reply so the handshake completes.
- [ ] 10.8 Port your stage 8 and 9 logic to the real header format: sequence numbers, acknowledgements, resend, window.
- [ ] 10.9 Implement the real closing sequence. Search: “tcp fin ack connection termination”.
- [ ] 10.10 Test: `nc` connects to your stack and echoes text. Then `curl` fetches a small page your stack serves.

Questions: why does TCP start sequence numbers at a random value? What is the maximum segment size and who decides it? What happens when a packet arrives for a connection you do not know?

## Stage 11: your own async runtime

The goal: remove tokio and run your server on a runtime you wrote, so you know what async does underneath.

- [ ] 11.1 Research non-blocking sockets and what “would block” means. Search: “non blocking socket ewouldblock”.
- [ ] 11.2 Research how the operating system reports which sockets are ready. Search: “epoll kqueue explained”.
- [ ] 11.3 Write an event loop by hand: one thread, many non-blocking sockets, no async keyword. Search: “rust mio poll”.
- [ ] 11.4 Rebuild the echo server on that event loop.
- [ ] 11.5 Research how Rust futures work: poll, pending, ready, waker. Search: “rust future poll waker explained”.
- [ ] 11.6 Write a small executor that runs futures to completion.
- [ ] 11.7 Connect the executor to your event loop so a task sleeps until its socket is ready.
- [ ] 11.8 Add timers to the runtime.
- [ ] 11.9 Run your stage 6 server on your runtime in place of tokio.
- [ ] 11.10 Load test it with your stage 7 tool and compare the numbers with tokio.

Questions: what does a waker do? Why must a future never block? What does tokio do that your runtime does not?

## Stage 12: an encrypted channel

The goal: nobody on the road can read or change your messages. You design the protocol and use well-tested libraries for the mathematics. Never invent your own cipher.

- [ ] 12.1 Capture your own traffic and confirm you can read every message in plain text.
- [ ] 12.2 Research the three things a secure channel needs: secrecy, integrity, and knowing who you are talking to. Search: “confidentiality integrity authentication”.
- [ ] 12.3 Research how two machines agree on a secret key over an open road. Search: “diffie hellman key exchange x25519”.
- [ ] 12.4 Add a key exchange to the start of your connection, using an established library.
- [ ] 12.5 Encrypt every frame with an authenticated cipher. Search: “aead chacha20 poly1305 rust”.
- [ ] 12.6 Give every frame a unique number that is never reused, and refuse repeated or old frames. Search: “nonce reuse replay attack”.
- [ ] 12.7 Prove the server’s identity with a long-term key the client already knows. Search: “ed25519 signature”.
- [ ] 12.8 Test: capture the traffic again and confirm nothing is readable. Change one byte in transit and confirm the receiver rejects it.
- [ ] 12.9 Read how TLS 1.3 solves the same problems and list what it has that yours lacks.

Then make it end to end, so a device that stores your data cannot read it:

- [ ] 12.10 Lock every change on the owner’s device with a key only the owner holds, before it is sent. Helper devices store it locked. Search: “end to end encryption explained”.
- [ ] 12.11 Derive the owner’s key from a recovery phrase they can write down. Search: “bip39 mnemonic key derivation”.
- [ ] 12.12 Add a second way back: split the key among trusted devices so that several together can restore it. Search: “shamir secret sharing”.
- [ ] 12.13 Test: read a helper’s disk directly and confirm nothing in it is readable.

Questions: what can an attacker in the middle do if the server’s identity is not checked? Why is reusing a number with the same key so dangerous? Why should real products use TLS and not a home-made protocol?

## Stage 13: speed

The goal: make the data path fast, and prove each improvement with a measurement.

- [ ] 13.1 Build a benchmark that reports messages per second and delay. Search: “rust criterion benchmark”.
- [ ] 13.2 Count how many times each message is copied between arriving and leaving.
- [ ] 13.3 Remove copies by sharing one buffer between receivers. Search: “rust bytes crate zero copy”.
- [ ] 13.4 Reuse buffers through a pool so the hot path does not ask for new memory.
- [ ] 13.5 Send many small messages in one write. Search: “vectored io writev”, “nagle algorithm tcp\_nodelay”.
- [ ] 13.6 Use several processor cores, each with its own event loop. Search: “so\_reuseport thread per core”.
- [ ] 13.7 On Linux, try the newer completion-based interface and compare. Search: “io\_uring rust”.
- [ ] 13.8 Write a results page: each change, the number before and the number after.

Questions: which change helped most and why? Which change made no difference? When is faster code not worth the added difficulty?

# Phase 3: storage

## Stage 14: files and durability

The goal: data you save is still there, and still correct, after the program is killed or the power goes off.

- [ ] 14.1 Research what happens between “write” returning and the data being on the disk. Search: “page cache fsync durability”.
- [ ] 14.2 Build an append-only log: each record is a length, a checksum and the data, added at the end of a file. Search: “rust file append write”, “crc32 checksum”.
- [ ] 14.3 Write the reader: go through the file record by record and verify each checksum.
- [ ] 14.4 Force the data to disk and measure what that costs per write. Search: “rust file sync\_all”.
- [ ] 14.5 Kill the program in the middle of writing, many times. On restart, detect the half-written last record and cut it off.
- [ ] 14.6 Damage one byte in the middle of the file by hand and confirm the reader catches it.
- [ ] 14.7 Group several writes into one sync and measure the gain. Search: “group commit”.

Questions: what can be lost if you never sync? Why a checksum on every record? What is the trade between safety and speed here?

## Stage 15: a key-value store

The goal: save a value under a key, read it back, delete it, and recover everything after a restart.

- [ ] 15.1 Design three operations: set, get, delete. Decide how each is written into your stage 14 log.
- [ ] 15.2 Keep an index in memory that maps each key to the position of its latest value in the file. Search: “bitcask design”.
- [ ] 15.3 Implement get by jumping straight to that position. Search: “rust file seek read\_exact”.
- [ ] 15.4 Implement delete with a marker record. Search: “tombstone database”.
- [ ] 15.5 On start, rebuild the index by reading the log.
- [ ] 15.6 The file only grows. Write a compaction that copies only live values to a new file and swaps it in safely. Search: “log compaction atomic rename”.
- [ ] 15.7 Split the log into several files with a size limit each.
- [ ] 15.8 Test: one million sets, kill the program at random moments, restart, and verify every confirmed write is present.

Questions: why is appending faster than changing data in place? What is the weakness of keeping every key in memory? How do you swap files so a crash at any moment is safe?

## Stage 16: a storage engine for data larger than memory

The goal: a store that holds far more data than fits in memory and can read keys in sorted order.

- [ ] 16.1 Research the two main designs and choose the log-structured one for this stage. Search: “lsm tree vs b-tree”.
- [ ] 16.2 Build the in-memory sorted table, protected by a write-ahead log. Search: “memtable write ahead log”.
- [ ] 16.3 When it is full, write it to disk as a sorted, unchangeable file with a small index. Search: “sstable format”.
- [ ] 16.4 Implement get across the memory table and all the files, newest first.
- [ ] 16.5 Add a filter that says quickly when a key is definitely not in a file. Search: “bloom filter”.
- [ ] 16.6 Merge files in the background and drop overwritten and deleted values. Search: “lsm compaction leveled”.
- [ ] 16.7 Implement a range read: all keys between two values, in order. Search: “merge iterator k-way merge”.
- [ ] 16.8 Keep a record of which files are live so a restart knows the true state. Search: “manifest file lsm”.
- [ ] 16.9 Test with a data set larger than your memory, with crashes during flush and during compaction.
- [ ] 16.10 Read how a B-tree stores data in fixed pages and write one page of notes comparing it with what you built.

Questions: why do writes stay fast as the data grows? What does compaction cost, and when does it hurt? When would a B-tree be the better choice?

## Stage 17: transactions and concurrency

The goal: many readers and writers at once, and several changes that succeed or fail together.

- [ ] 17.1 Research the four promises a database makes. Search: “acid properties explained”.
- [ ] 17.2 Apply a batch of writes as one unit: after a crash, all of them are there or none.
- [ ] 17.3 Give every write a version number and keep old versions. Search: “mvcc multi version concurrency control”.
- [ ] 17.4 Let a reader see the data exactly as it was at one moment while writers continue. Search: “snapshot isolation”.
- [ ] 17.5 Detect two transactions changing the same key and make one of them fail and retry. Search: “optimistic concurrency control write conflict”.
- [ ] 17.6 Remove old versions that no reader can still see.
- [ ] 17.7 Test with many threads moving amounts between keys. The total must never change. Search: “bank transfer test database isolation”.

Questions: what can go wrong when two writers read, then both write? Why do readers not block writers in your design? What does your store still allow that a stricter database forbids?

## Stage 18: a database server

The goal: put the storage engine behind your own network protocol, so other machines can use it.

- [ ] 18.1 Design the requests and replies: get, set, delete, range, begin, commit. Reuse your stage 5 framing.
- [ ] 18.2 Serve the storage engine through your async server.
- [ ] 18.3 Write a client library and a command-line client.
- [ ] 18.4 Keep storage work from stalling the network loop. Search: “blocking io in async spawn\_blocking”.
- [ ] 18.5 Tell the client a write succeeded only after it is safely on disk.
- [ ] 18.6 Load test with your stage 7 tool: operations per second and delay, for reads and for writes.
- [ ] 18.7 Kill the server under load, restart it, and verify no confirmed write was lost.
- [ ] 18.8 Write the results page for the whole phase.

Questions: what does the client know if the connection drops before the reply? Where is the time going, network or disk? What would you need before trusting this with real money?

# Phase 4: the operating system

Every stage in this phase replaces something the database server was borrowing with something you wrote.

## Stage 19: your own memory allocator

The goal: the server gets its memory from an allocator you wrote.

- [ ] 19.1 Research what happens when a program asks for memory: stack, heap, and how the heap is obtained from the operating system. Search: “how malloc works”, “mmap anonymous memory”.
- [ ] 19.2 Research how Rust lets you replace the allocator, and what `unsafe` means and promises. Search: “rust GlobalAlloc trait”, “rust unsafe explained”.
- [ ] 19.3 Write the simplest allocator: hand out memory from one big block and never take it back. Search: “bump allocator”.
- [ ] 19.4 Write one that reuses freed memory through a list of free blocks. Search: “free list allocator”.
- [ ] 19.5 Add separate lists for common sizes. Search: “size class slab allocator”.
- [ ] 19.6 Make it safe for many threads, then reduce the waiting with a small store per thread. Search: “thread local cache allocator”.
- [ ] 19.7 Check it for memory errors with tools. Search: “rust miri”, “address sanitizer rust”.
- [ ] 19.8 Run the database server on your allocator and compare speed and memory with the default.

Questions: what is fragmentation and where did you see it? Why does every allocation need a recorded size? What did `unsafe` let you get wrong?

## Stage 20: processes and system calls

The goal: a supervisor program that starts your server, watches it, restarts it when it dies, and shuts it down cleanly.

- [ ] 20.1 Research what a system call is and watch the ones your server makes. Search: “what is a system call”, “strace”.
- [ ] 20.2 Start another program from yours and wait for it to finish, using the low-level calls. Search: “fork exec wait”, “rust nix crate”.
- [ ] 20.3 Connect two programs with a pipe and capture a program’s output. Search: “pipe dup2 file descriptor”.
- [ ] 20.4 Catch signals and shut the server down cleanly: stop accepting, finish current work, sync to disk. Search: “sigterm graceful shutdown”.
- [ ] 20.5 Build the supervisor: start the server, detect that it died, restart it, and give up after repeated failures.
- [ ] 20.6 Make the server run in the background as a service. Search: “daemon process setsid”.
- [ ] 20.7 Limit the memory and open files the server may use. Search: “setrlimit”, “linux cgroups”.
- [ ] 20.8 Read the file through memory mapping in one read path and compare with normal reads. Search: “mmap file rust”.

Questions: what exactly is copied when a process is duplicated? What is a file descriptor? What must a clean shutdown guarantee?

## Stage 21: threads and locks from below

The goal: replace the locks, channels and thread pool your code uses with your own.

- [ ] 21.1 Research atomic operations and memory ordering. Search: “rust atomics and locks book”.
- [ ] 21.2 Write a lock that waits by spinning, and test it. Search: “spinlock compare and swap”.
- [ ] 21.3 Write a real lock that puts waiting threads to sleep. Search: “futex mutex implementation”.
- [ ] 21.4 Write a channel from your lock and a condition variable.
- [ ] 21.5 Write a thread pool with a work queue.
- [ ] 21.6 Write a queue that needs no lock for one sender and one receiver. Search: “lock free spsc ring buffer”.
- [ ] 21.7 Hunt for ordering bugs with a tool that tries every interleaving. Search: “rust loom”.
- [ ] 21.8 Run the storage engine on your lock, channel and pool, and compare with the standard ones.

Questions: what is a data race, exactly? Why is spinning sometimes faster and usually worse? What is the ABA problem?

## Stage 22: a small kernel

The goal: see the bottom layer by writing a tiny operating system kernel that boots in an emulator. This is the one stage that stands beside the product, not inside it.

- [ ] 22.1 Build a Rust program that runs with no operating system and no standard library. Search: “writing an os in rust”.
- [ ] 22.2 Boot it in an emulator and print text to the screen. Search: “qemu x86\_64 bare metal rust”.
- [ ] 22.3 Handle processor exceptions and hardware interrupts. Search: “interrupt descriptor table”.
- [ ] 22.4 Read the keyboard and a timer through interrupts.
- [ ] 22.5 Set up virtual memory with page tables. Search: “paging page tables x86\_64”.
- [ ] 22.6 Give the kernel a heap using your stage 19 allocator.
- [ ] 22.7 Run several tasks and switch between them on the timer. Search: “preemptive scheduler context switch”.
- [ ] 22.8 Add one system call that a task can make to print text.

Questions: what does the processor do when an interrupt arrives? How does virtual memory keep programs apart? What does an operating system do for a program that you had to do yourself here?

# Phase 5: many machines

## Stage 23: replication

The goal: three copies of your database on three machines that stay in agreement, and keep serving when one dies.

- [ ] 23.1 Research why copying data between machines is hard. Search: “cap theorem”, “split brain”.
- [ ] 23.2 Read the Raft paper and write a summary in your own words. Search: “raft consensus paper”, “raft visualization”.
- [ ] 23.3 Implement leader election among three servers, over your own network protocol.
- [ ] 23.4 Implement the replicated log: the leader sends each write to the others.
- [ ] 23.5 Confirm a write to the client only after most servers have it safely on disk.
- [ ] 23.6 Apply confirmed entries to your storage engine on every server.
- [ ] 23.7 Make a server that was down catch up when it returns, including by sending it a full copy. Search: “raft snapshot install”.
- [ ] 23.8 Put your stage 9 bad road between the servers: drop, delay and cut links while clients write.
- [ ] 23.9 Check the history of every test run for wrong answers. Search: “linearizability checker”, “jepsen”.

Questions: why most, and not all, of the servers? What happens to a write the old leader accepted but never confirmed? What can a client safely assume after a timeout?

## Stage 24: working apart and catching up

The goal: every device keeps working with no connection, changes flow to helper devices as they happen, and devices that were apart end up with the same data.

- [ ] 24.1 Make each device save every change to its own storage engine first, with no network needed.
- [ ] 24.2 Run three jobs side by side for each change: show it, save it locally, send it. None may wait for another.
- [ ] 24.3 Send each change to several helper devices at once and count it as held when the first one confirms.
- [ ] 24.4 Show the state of each change to the application: local only, or held by a helper.
- [ ] 24.5 Give every change an identity and an order that works without a shared clock. Search: “lamport clock”, “vector clock”, “hybrid logical clock”.
- [ ] 24.6 When a device reconnects, work out what each side is missing without sending everything. Search: “anti entropy merkle tree sync”.
- [ ] 24.7 Research merge rules that always reach the same result in any order. Search: “crdt explained”, “last writer wins register”.
- [ ] 24.8 Implement merging for a simple record, then for a piece of text edited on two devices. Search: “sequence crdt text editing”.
- [ ] 24.9 Where no rule can decide, keep both versions and report the conflict to the application.
- [ ] 24.10 Restore a brand new device from the helpers using only the owner’s key.
- [ ] 24.11 Build a small terminal editor on the engine as the test application: type, cut the power, come back, and nothing typed is missing.
- [ ] 24.12 Test: two devices edit the same text while apart for an hour of simulated time, then reconnect through the bad road. Both end with identical text.

Questions: when do you need all machines to agree first (stage 23), and when is merging afterwards enough? What can still be lost, and in exactly which instant? Why must a helper never be able to tell what it is storing?

## Stage 25: the finished system

The goal: one product, measured against a real one, with the whole story written down.

- [ ] 25.1 Make your server understand the Redis protocol for get, set and delete, so existing tools can talk to it. Search: “redis resp protocol specification”.
- [ ] 25.2 Connect with the standard Redis command-line client and run commands against your system.
- [ ] 25.3 Run the standard Redis benchmark tool against your system and against Redis itself, on the same machine. Record both.
- [ ] 25.4 Explain every large difference in the numbers.
- [ ] 25.5 Run the full failure test one last time: cut the power while typing, kill devices, cut links, fill the disk, and verify nothing that was confirmed is ever lost.
- [ ] 25.6 Write the architecture document: every layer, why it is built that way, and what you would change.
- [ ] 25.7 Write the story: the mistakes at the start, what each stage improved, with the numbers to prove it.
- [ ] 25.8 Plan the video series from that story, one episode per stage.

Questions: where is your system slower than Redis and why? What does it guarantee that a single Redis server does not? What would it take to run this in production?

# The finished solution

When stage 25 is ticked, you have one working system and the full record of how it came to be.

**What it is.** An engine that developers put inside their applications. Every change a person makes is shown, saved on their own device and sent locked to other devices, all at once. It keeps working with no connection, loses nothing in a power cut, restores a dead device from the others, and brings devices that were apart back to the same data.

**What it proves.** Each guarantee is backed by a test you wrote and ran: no confirmed write lost under crashes, correct delivery under 40% packet loss, agreement between machines under cut links, and numbers measured against Redis.

**What is yours.** The delivery protocol, the runtime, the encrypted channel, the storage engine, the allocator, the locks and the consensus. Every layer, with its design written down and its mistakes recorded.

**What you can say.** This is what I built while learning systems programming. It started as a program that echoed “hello”. These are the mistakes I made, these are the improvements, and here is the system, tested and measured.

**What it is not.** It is not a replacement for Redis or a production database. Those have years of hardening behind them. This is proof, in working code, that you understand how such systems are made from the bottom up.
