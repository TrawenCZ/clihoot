<img src="./assets/welcome.png">

## What's Clihoot and why are you in love already? 🤔

**Ever woke up, wanted to play Kahoot but realized you don't have a browser? 😟**

**We all have this kinda mornings, but don't you worry anymore cuttie! We're here to help!🎉**

This is not just an state of the art code base, it's a never-ending story we are going to forge *together*.

Try *Clihoot* - a Kahoot (⬅️🥴) alternative in terminal user interface.

> ⚠️ Independent studies found out this application is highly addictive and users tends to create a deep relationships leading to multiple euphoric stages.

### Blazingly fast 🚀, edge cutting performance 🏎️, uses Rust btw

<br />

## Getting started with Development 🛠️

The development mode currently only supports Linux-based operation systems (but we plan to extend this in the future! 🤗). 

1. 🔊 To be able to play audio in the background, you will need the ALSA development files (yep, some technical stuff 🥱). These are provided as part of the `libasound2-dev` package on Debian and Ubuntu distributions

    <details>
    <summary>Debian (Ubuntu)</summary>

    ```bash
    sudo apt install libasound2-dev
    ```

    </details>

    and `alsa-lib-devel` on Fedora


    <details>
    <summary>Fedora</summary>

    ```bash
    dnf install alsa-lib-devel
    ```

    </details>

    > 🗒️ Note that you are not forced to use this feature, it is even *disabled by default*. You can enable it by including `--features audio` flag in cargo-based commands (e.g., `cargo run --features audio`).

    <br />


2. ✨ And yeah, that's it, just run 

    ```bash
    cargo run
    ```

    and **enjoy**! (or *suffer*, that's optional)

<br />



**Hint💡**

If you want to try out some stuff, there is an example question set ready for you. You can find it in the [examples folder](./examples/example_question_set.json). Have fun!

---
<sub>Created in 2025 by Přemysl Bednárek, Frederik Fedorko, Marek Skácelík and Adam Slíva.</sub>

