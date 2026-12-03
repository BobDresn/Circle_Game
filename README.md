Simple Circle Game
==================

My first game project with a low level language like Rust
---------------------------------------------------------

Thanks for taking a look at my game! Dodge the circles and survive as long as you can.

Game modes
----------
- **Easy / Normal / Hard**: a fixed number of enemies (10 / 15 / 20) at a fixed speed (80% / 100% / 120%). When you die you respawn in the middle with 2 seconds of protection; each life's time is tracked, along with your best life and deaths.
- **Hardcore**: one life. A new enemy appears every 3 seconds and enemies get 1% faster every second (up to 2x).

Every game starts with 2 seconds of protection (your circle blinks). Your score is how long you stay alive.

Controls
--------
- **W A S D**: move
- **Esc** or **P**: open / close the pause menu
- Menus: mouse, or **W/S** (or arrow keys) and **Enter**

Built with Bevy 0.20 (needs Rust 1.97.1 or newer, run `rustup update`).

I want to add on in the future to add a GUI and on screen timer, with a highscore and leaderboard. Eventually I hope to learn networking and add a multiplayer option to it as well. 

