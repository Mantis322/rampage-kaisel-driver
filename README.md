<p align="center">
  <img src="./assets/readme/hero.en.svg" width="100%" alt="Kaisel: set how deep every key has to go, and how it lights up. Four keys shown from the side, each with its own actuation point.">
</p>

<p align="center"><b>English</b> · <a href="./README.tr.md">Türkçe</a></p>

Kaisel is a small desktop app for the Rampage Kaisel keyboard. Pick one key or many, set where they press and release, and write the result to the keyboard.

<p align="center">
  <img src="./assets/readme/app.png" width="100%" alt="The app with W, A, S and D selected: sliders for press point, release point, bottom dead zone and Rapid Trigger, next to a gauge of key travel.">
</p>

## What you can do

- **Tune each key.** Set the press point (0.1 to 3.4 mm), the release point and the bottom dead zone.
- **Use Rapid Trigger where you want it.** Turn it on for WASD only, for example, with separate press and release sensitivity.
- **See the real depth.** Live test shows how far each key is pressed as you press it.
- **Change the lighting.** Choose an effect, color, brightness and speed, or color keys one by one.
- **Switch between the keyboard's three profiles.**
- **Go back.** Before its first write to a profile, the app saves a backup to `Kaisel Yedekleri` in your home folder.
- **Start with your computer.** On by default once installed; turn it off in the installer (Windows) or at the bottom of the app. Kaisel then starts minimized.

## Install

You need [Rust](https://rustup.rs). To run the app without installing it:

```powershell
cargo run --release
```

**Windows installer.** Install [Inno Setup 6](https://jrsoftware.org/isinfo.php), then run:

```powershell
powershell -ExecutionPolicy Bypass -File packaging/windows.ps1
```

**Mac package.** On a Mac, run `bash packaging/macos.sh`. Without one, open **Actions > Mac paketi > Run workflow** on GitHub. The Mac version has not been tried on a real Mac yet. Live test may need permission in **System Settings > Privacy & Security > Input Monitoring**.

Both packages are created in `dist`; on GitHub, download the Mac one from the finished run. They are unsigned, so Windows and macOS may warn you the first time you open them.

## First use

The app's interface is in Turkish. These are the labels you need:

| Label | Meaning |
| --- | --- |
| Tuşlar / Işık | Keys / Lighting |
| Basma noktası / Bırakma noktası | Press point / Release point |
| Alt ölü bölge | Bottom dead zone |
| Canlı test | Live test |
| Uygula / Vazgeç | Apply / Discard |
| Yedeğe dön | Restore the backup |
| Bilgisayar açılınca başlat | Start with the computer |

1. Connect the keyboard with its cable and open the app.
2. Click a key. Drag or hold Ctrl to select several, or use a shortcut such as **WASD**.
3. Move the sliders, then click **Uygula**. Your changes are not written to the keyboard before that.

## Supported keyboard

The app writes only to the Rampage Kaisel with USB ID `3151:5029` and model number 3114. It never updates firmware. This is an unofficial project, not made by Rampage.

## Thanks

The keyboard protocol was worked out with the help of [monsgeek-akko-linux](https://github.com/echtzeit-solutions/monsgeek-akko-linux/blob/HEAD/docs/PROTOCOL.md) and [FUN60-Driver](https://github.com/thatsdai00/FUN60-Driver).
