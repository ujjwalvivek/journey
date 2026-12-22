# Strike A Note, as WebAssembly

[![npm](https://echopoint.ujjwalvivek.com/svg/badges/npm?package=journey-engine&leftText=npm&logo=npm&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://www.npmjs.com/package/@ujjwalvivek/journey-engine) [![journey-engine](https://echopoint.ujjwalvivek.com/svg/badges/cargo?crate=journey-engine&leftText=journey-engine&logo=rust&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://crates.io/crates/journey-engine) [![docs](https://echopoint.ujjwalvivek.com/svg/badges/docs?logo=docs&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://docs.journey.ujjwalvivek.com) [![release](https://echopoint.ujjwalvivek.com/svg/badges/release?repo=journey&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/releases) [![license](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=license&rightText=MIT&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/blob/main/LICENSE)

The whole of Strike A Note, built for the browser. It runs on [Journey Engine](https://crates.io/crates/journey-engine), a 2D engine written from scratch in Rust on wgpu, and this package is that game compiled to WebAssembly with `wasm-pack`. Every release is kept here, so any version of the game can still be played.

[![Play it in the browser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=play&rightText=in%20the%20browser&logo=game&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://journey.ujjwalvivek.com) [![Watch the teaser](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=watch&rightText=the%20teaser&logo=star&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey/blob/main/media/teaser/teaser.mp4) [![source](https://echopoint.ujjwalvivek.com/svg/badges/custom?leftText=source&rightText=github&logo=github&bg=111111&badgeColor=2b2b2b&textColor=e8e8e8&border=555555&borderWidth=2&rx=0&px=6&py=4)](https://github.com/ujjwalvivek/journey)

<a href="https://github.com/ujjwalvivek/journey/blob/main/media/teaser/teaser.mp4"><img src="https://raw.githubusercontent.com/ujjwalvivek/journey/main/docs/assets/teaser.gif" width="100%" alt="Strike A Note: a tuner fights her way down a bell foundry"></a>

*The picture links to the whole teaser, 75 seconds, with sound.*

## The game

A foundry has cast bells for its city for longer than anyone remembers, and everyone in it has gone deaf. Now it is melting every bell it ever made into one. You are the tuner from the top of the tower, and you go down.

It is a hard action platformer about parrying. A parry rings an enemy's armour and leaves them open, and somebody who is open is also something to swing from. Six floors, six bosses, start to credits. All of its art is drawn in code and its score is played note by note as you fight; there are no sprite sheets.

<img src="https://raw.githubusercontent.com/ujjwalvivek/journey/main/docs/assets/controls.png" width="100%" alt="Move: A and D, or the stick. Jump: Space, or A on the gamepad. Strike: left mouse, or X. Parry: right mouse, or LB. Dash: Shift, or RT. Hook, held to swing: Alt, or RB. The long note: E, or Y. Book and skills: Tab, or View.">

Grey is the keyboard and mouse, blue the gamepad (standard Gamepad API layout).

## Play a version

Add `?v=` and a version to the game's address to play that release from this package, for example [journey.ujjwalvivek.com/?v=1.6.0](https://journey.ujjwalvivek.com/?v=1.6.0).

## Run it on your own page

The package's default export starts the game. It adds a canvas to the page's `<body>` and fires `journey:first-frame` on `window` once the first frame is drawn. Start it after a click, a tap or a key press, because browsers only let a page play sound after one.

```html
<!doctype html>
<html lang="en">
<body style="margin: 0; height: 100vh; overflow: hidden; background: rgb(10, 10, 13)">
  <button id="start">Play</button>
  <script type="module">
    const version = "1.6.0"; // any version published here
    document.getElementById("start").addEventListener("click", async (event) => {
      event.target.remove();
      window.addEventListener("journey:first-frame", () => console.log("Running"), { once: true });
      const { default: init } = await import(
        `https://cdn.jsdelivr.net/npm/@ujjwalvivek/journey-engine@${version}/game.js`
      );
      await init();
    }, { once: true });
  </script>
</body>
</html>
```

The page needs WebGPU or WebGL2. The engine picks WebGPU where the browser has it.

## Learn more

- [Engine API](https://docs.journey.ujjwalvivek.com/ENGINE_API.html) and [how the engine works inside](https://docs.journey.ujjwalvivek.com/TECHNICAL_DOCUMENTATION.html)
- [Release notes](https://github.com/ujjwalvivek/journey/blob/main/RELEASE_NOTES.md)
- [Downloads for Windows, Linux and macOS](https://github.com/ujjwalvivek/journey/releases/latest)
- [Blog](https://ujjwalvivek.com/blog/)

Licensed under [MIT](https://github.com/ujjwalvivek/journey/blob/main/LICENSE).
