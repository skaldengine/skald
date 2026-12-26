The newest state of Skald, built automatically. It is for everybody who wants to try what is new and tell us what breaks, not for a game you are about to publish. Make a copy of a project before you open it with this version. The last finished version is [here](https://github.com/{repo}/releases/latest).

Commit [`{short}`](https://github.com/{repo}/commit/{commit}) from {date}{since}.

**Playing together:** the network protocol is 9 from now on, so this version cannot play with older nightlies, 0.2.1 or 0.2.2. Everybody in a game needs the same one.

**New since the third nightly of December 26**, the one from the late morning:

- Small graphics cards: 3D games on cards without mesh shaders and ray queries now have water, shadows of lamps that cost less, and trees far away. The editor begins there with the quality *low*, says so once, and *Settings* → *Quality of the pictures* changes it.
- Menus and displays of a game can be made in a window of the editor, with a picture, sample values and a way to try them. [Your first screen](https://github.com/{repo}/blob/{commit}/docs/en/first-screen.md) goes through it.
- A script can be stopped at a line in the editor. You see its values, go back in time during the stop and go on.
- Changes of an agent: the scene can be seen before and after, and packages, versions and builds ask you first. A command that waits for your yes ends with exit code 3, so nothing goes on as if it had happened.
- `skald new` makes `thirdperson`, `topdown2d` and `empty` of objects, like `puzzle` before. The other kinds follow.
- *Object* › *3D object* puts a cube, a sphere, a cylinder, a capsule, a plane or a ramp into the scene.
- A page made with `skald build --web` brings the texts of all licences along.
- Repaired: `skald assets add` takes a name with `--name`. Scenes of objects with `spin`, `door` or `pickup` open in the editor. Play pressed while the game is still loading begins as soon as it is there. Undoing a block no longer ends with an error.

**Games made with an older version:** 2D platform games and metroidvanias need one command in the folder of the game: `skald package add platformer`. A new game of these two kinds needs the internet the first time, because it loads this package. Games that use slashes, spells or strikes of the engine need `skald package add effects`. Games with cars need `skald package add cars`, games with races `skald package add racing`.

**In a browser:** {player}

**What is not proven**

- No real Intel UHD or Iris Xe has shown this version yet, neither in 2D nor in 3D. Menus are drawn in a plainer way there, which was only seen on another card that plays the part of one. If the card stops all the same, open the editor and press Play again, it then takes the next simpler way. The same goes for other cards without mesh shaders and ray queries.
- On such cards effects are still missing, water has no swell, it reflects only what is in the picture, and trees in a wood cast no shadow.
- The automatic build has no graphics card. It makes, checks and plays a game without a picture.
- On Linux nobody has run Skald with a graphics card.
- {tests}

| File | |
|---|---|
| `skald-nightly-windows-x86_64.zip` | The engine with editor for Windows. Unpack it and start `skald.exe`, or let the Skald Hub install it |
| `skald-nightly-linux-x86_64.tar.gz` | The same for Linux |
| `skald-server-…` | Only the server, without window and sound. The engine already contains all three |
| `SHA256SUMS` | Checksums of the other files |
