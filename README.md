<p align="center">
  <img src="./assets/readme/hero.en.svg" width="100%" alt="Kaisel: set how deep every key has to go, and how it lights up. Four keys shown from the side, each with its own actuation point.">
</p>

<p align="center"><a href="#english">English</a> · <a href="#türkçe">Türkçe</a></p>

<p align="center">
  <a href="https://github.com/Mantis322/rampage-kaisel-driver/releases/latest"><b>Download for Windows · Windows için indir</b></a>
</p>

<p align="center">
  <img src="./assets/readme/app.en.png" width="100%" alt="The app with W, A, S and D selected: sliders for press point, release point, bottom dead zone and Rapid Trigger, next to a gauge of key travel.">
</p>

## English

Kaisel is a small desktop app for the Rampage Kaisel keyboard. Pick one key or many, set where they press and release, and write the result to the keyboard.

### Install

**Windows.** Open the [latest release](https://github.com/Mantis322/rampage-kaisel-driver/releases/latest), download the `Kaisel-Setup` file and run it. The installer is unsigned, so Windows may warn you: choose **More info > Run anyway**.

**Mac.** There is no ready-made download yet. With [Rust](https://rustup.rs) installed, run `bash packaging/macos.sh` in the project folder; the package is created in `dist`. The Mac version has not been tried on a real Mac yet. Live test may need permission in **System Settings > Privacy & Security > Input Monitoring**.

### What you can do

- **Tune each key.** Set the press point (0.1 to 3.4 mm), the release point and the bottom dead zone.
- **Use Rapid Trigger where you want it.** Turn it on for WASD only, for example, with separate press and release sensitivity.
- **See the real depth.** Live test shows how far each key is pressed as you press it.
- **Change the lighting.** Choose an effect, color, brightness and speed, or color keys one by one.
- **Switch between the keyboard's three profiles.**
- **Record macros.** Record up to 16, edit the delays and put them on any key except Fn. They are stored in the keyboard and shared by the three profiles.
- **Back up and go back.** **Back up** saves the current profile and the macros. The app also keeps the original settings from before its first write. Both are in `Kaisel Yedekleri` in your home folder.
- **Start with your computer.** On by default once installed; turn it off in the installer (Windows) or at the bottom of the app. Kaisel then starts minimized.
- **Use it in English or Turkish.** Switch at the bottom of the window.

<p align="center">
  <img src="./assets/readme/macros.en.png" width="100%" alt="The Macros page: macro M3 is on the End key, with its recorded key presses and delays listed on the right.">
</p>

### First use

1. Connect the keyboard with its cable and open the app.
2. Click a key. Drag or hold Ctrl to select several, or use a shortcut such as **WASD**.
3. Move the sliders, then click **Apply**. Your changes are not written to the keyboard before that.

### Supported keyboard

The app writes only to the Rampage Kaisel with USB ID `3151:5029` and model number 3114. It never updates firmware. This is an unofficial project, not made by Rampage.

### Build it yourself

With [Rust](https://rustup.rs) installed, `cargo run --release` starts the app. To create the Windows installer, also install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run:

```powershell
powershell -ExecutionPolicy Bypass -File packaging/windows.ps1
```

The keyboard protocol was worked out with the help of [monsgeek-akko-linux](https://github.com/echtzeit-solutions/monsgeek-akko-linux/blob/HEAD/docs/PROTOCOL.md) and [FUN60-Driver](https://github.com/thatsdai00/FUN60-Driver).

## Türkçe

<p align="center">
  <img src="./assets/readme/hero.tr.svg" width="100%" alt="Kaisel: her tuşun basma derinliğini ve ışığını kendin ayarla. Yandan görünen dört tuş, her birinin kendi basma noktasıyla.">
</p>

Kaisel, Rampage Kaisel klavyesi için küçük bir masaüstü uygulaması. Bir ya da birçok tuş seç, nerede basılıp nerede bırakılacağını ayarla, sonucu klavyeye yaz.

<p align="center">
  <img src="./assets/readme/app.tr.png" width="100%" alt="Uygulamada W, A, S ve D seçili: basma noktası, bırakma noktası, alt ölü bölge ve Rapid Trigger ayarları, yanında tuş yolu göstergesi.">
</p>

### Kurulum

**Windows.** [Son sürümü](https://github.com/Mantis322/rampage-kaisel-driver/releases/latest) aç, `Kaisel-Setup` dosyasını indirip çalıştır. Kurulum dosyası imzasız olduğu için Windows uyarabilir: **Ek bilgi > Yine de çalıştır** de.

**Mac.** Henüz hazır bir indirme yok. [Rust](https://rustup.rs) kuruluysa proje klasöründe `bash packaging/macos.sh` komutunu çalıştır; paket `dist` klasöründe oluşur. Mac sürümü henüz gerçek bir Mac'te denenmedi. Canlı test için **Sistem Ayarları > Gizlilik ve Güvenlik > Giriş İzleme** izni gerekebilir.

### Neler yapabilirsin

- **Her tuşu ayrı ayarla.** Basma noktasını (0,1 - 3,4 mm), bırakma noktasını ve alt ölü bölgeyi belirle.
- **Rapid Trigger'ı istediğin tuşta aç.** Örneğin yalnızca WASD'de. Basış ve bırakış hassasiyeti ayrı ayarlanır.
- **Gerçek derinliği gör.** Canlı test, bastığın tuşun ne kadar indiğini anında gösterir.
- **Işığı değiştir.** Efekt, renk, parlaklık ve hız seç ya da tuşları tek tek boya.
- **Klavyenin üç profili arasında geç.**
- **Makro kaydet.** 16 makroya kadar kaydet, süreleri düzenle ve Fn dışında istediğin tuşa ata. Makrolar klavyenin içinde durur ve üç profilde ortaktır.
- **Yedekle ve geri dön.** **Yedekle**, o anki profili ve makroları saklar. Uygulama, ilk yazmasından önceki ayarları da ayrıca tutar. İkisi de kullanıcı klasöründeki `Kaisel Yedekleri` klasöründedir.
- **Bilgisayarla birlikte başlat.** Kurulunca açık gelir; Windows'ta kurulum sırasında, her zaman da uygulamanın altından kapatabilirsin. Kaisel simge durumunda başlar.
- **Türkçe ya da İngilizce kullan.** Dili pencerenin altından değiştir.

<p align="center">
  <img src="./assets/readme/macros.tr.png" width="100%" alt="Makro sayfası: M3 makrosu End tuşuna atanmış, kaydedilen basışlar ve süreler sağda listeleniyor.">
</p>

### İlk kullanım

1. Klavyeyi kablosuyla bağla ve uygulamayı aç.
2. Bir tuşa tıkla. Birden fazlası için sürükle, Ctrl'ye basılı tut ya da **WASD** gibi bir kısayol kullan.
3. Ayarları değiştir, sonra **Uygula**'ya bas. Değişikliklerin ondan önce klavyeye yazılmaz.

### Desteklenen klavye

Uygulama yalnızca USB kimliği `3151:5029`, model numarası 3114 olan Rampage Kaisel'e yazar. Firmware güncellemesi yapmaz. Bu resmî bir Rampage uygulaması değildir.

### Kendin derle

[Rust](https://rustup.rs) kuruluysa `cargo run --release` uygulamayı başlatır. Windows kurulum dosyasını üretmek için [Inno Setup 6](https://jrsoftware.org/isinfo.php)'yı da kur ve şunu çalıştır:

```powershell
powershell -ExecutionPolicy Bypass -File packaging/windows.ps1
```

Klavyenin protokolü [monsgeek-akko-linux](https://github.com/echtzeit-solutions/monsgeek-akko-linux/blob/HEAD/docs/PROTOCOL.md) ve [FUN60-Driver](https://github.com/thatsdai00/FUN60-Driver) projelerinin yardımıyla çözüldü.
