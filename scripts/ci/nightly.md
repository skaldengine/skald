The newest state of Skald, built automatically. It is for everybody who wants to try what is new and tell us what breaks, not for a game you are about to publish. Make a copy of a project before you open it with this version. The last finished version is [here](https://github.com/{repo}/releases/latest).

Commit [`{short}`](https://github.com/{repo}/commit/{commit}) from {date}{since}.

**Playing together:** the network protocol is 9 from now on, so this version cannot play with older nightlies, 0.2.1 or 0.2.2. Everybody in a game needs the same one.

**New since the second nightly of December 26**, the one from the early morning:

- Intel graphics inside the processor: Play stopped the graphics card on an Intel UHD. The menus and texts of a game are now drawn in a plainer way there. If the card stops all the same, the next start takes a simpler way by itself, and the editor opens again with your work.
- 3D games on cards without mesh shaders and ray queries now have lamps with shadows, grass, fog, rain and snow. Water, reflections and effects are still missing there.
- In the editor a thing follows the mouse while you drag it. Before, only its frame moved. Grips also work in 2D and inside prefabs.
- Scenes can be made of objects with scripts as components, `skald new --kind puzzle` shows how. The other kinds of games follow.
- Free models, surfaces and skies can be found and loaded from the editor.
- Changes of an agent can be looked at in the scene before you accept them.
- Games for the browser keep their settings and saved games.

**Games made with an older version:** 2D platform games and metroidvanias need one command in the folder of the game: `skald package add platformer`. A new game of these two kinds needs the internet the first time, because it loads this package. Games that use slashes, spells or strikes of the engine need `skald package add effects`. Games with cars need `skald package add cars`, games with races `skald package add racing`.

**In a browser:** {player}

**What is not proven**

- No real Intel UHD has shown this version yet, neither in 2D nor in 3D. The plainer way was only seen on another card that plays the part of one. The same goes for other cards without mesh shaders and ray queries.
- The automatic build has no graphics card. It makes, checks and plays a game without a picture.
- On Linux nobody has run Skald with a graphics card.
- {tests}

| File | |
|---|---|
| `skald-nightly-windows-x86_64.zip` | The engine with editor for Windows. Unpack it and start `skald.exe`, or let the Skald Hub install it |
| `skald-nightly-linux-x86_64.tar.gz` | The same for Linux |
| `skald-server-…` | Only the server, without window and sound. The engine already contains all three |
| `SHA256SUMS` | Checksums of the other files |
