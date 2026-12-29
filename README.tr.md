<p align="center">
  <img src="./assets/readme/hero.tr.svg" width="100%" alt="Kaisel: her tuşun basma derinliğini ve ışığını kendin ayarla. Yandan görünen dört tuş, her birinin kendi basma noktasıyla.">
</p>

<p align="center"><a href="./README.md">English</a> · <b>Türkçe</b></p>

Kaisel, Rampage Kaisel klavyesi için küçük bir masaüstü uygulaması. Bir ya da birçok tuş seç, nerede basılıp nerede bırakılacağını ayarla, sonucu klavyeye yaz.

<p align="center">
  <img src="./assets/readme/app.png" width="100%" alt="Uygulamada W, A, S ve D seçili: basma noktası, bırakma noktası, alt ölü bölge ve Rapid Trigger ayarları, yanında tuş yolu göstergesi.">
</p>

## Neler yapabilirsin

- **Her tuşu ayrı ayarla.** Basma noktasını (0,1 - 3,4 mm), bırakma noktasını ve alt ölü bölgeyi belirle.
- **Rapid Trigger'ı istediğin tuşta aç.** Örneğin yalnızca WASD'de. Basış ve bırakış hassasiyeti ayrı ayarlanır.
- **Gerçek derinliği gör.** Canlı test, bastığın tuşun ne kadar indiğini anında gösterir.
- **Işığı değiştir.** Efekt, renk, parlaklık ve hız seç ya da tuşları tek tek boya.
- **Klavyenin üç profili arasında geç.**
- **Geri dön.** Uygulama bir profile ilk kez yazmadan önce kullanıcı klasöründeki `Kaisel Yedekleri` klasörüne yedek alır.
- **Bilgisayarla birlikte başlat.** Kurulunca açık gelir; Windows'ta kurulum sırasında, her zaman da uygulamanın altından kapatabilirsin. Kaisel simge durumunda başlar.

## Kurulum

[Rust](https://rustup.rs) gerekir. Uygulamayı kurmadan çalıştırmak için:

```powershell
cargo run --release
```

**Windows kurulum dosyası.** [Inno Setup 6](https://jrsoftware.org/isinfo.php)'yı kur, sonra şunu çalıştır:

```powershell
powershell -ExecutionPolicy Bypass -File packaging/windows.ps1
```

**Mac paketi.** Mac'te `bash packaging/macos.sh` komutunu çalıştır. Mac'in yoksa GitHub'da **Actions > Mac paketi > Run workflow** yolunu izle. Mac sürümü henüz gerçek bir Mac'te denenmedi. Canlı test için **Sistem Ayarları > Gizlilik ve Güvenlik > Giriş İzleme** izni gerekebilir.

İki paket de `dist` klasöründe oluşur; GitHub'da derlersen Mac paketini biten çalışmanın sayfasından indir. Paketler imzasız olduğu için Windows ve macOS ilk açılışta uyarabilir.

## İlk kullanım

1. Klavyeyi kablosuyla bağla ve uygulamayı aç.
2. Bir tuşa tıkla. Birden fazlası için sürükle, Ctrl'ye basılı tut ya da **WASD** gibi bir kısayol kullan.
3. Ayarları değiştir, sonra **Uygula**'ya bas. Değişikliklerin ondan önce klavyeye yazılmaz.

## Desteklenen klavye

Uygulama yalnızca USB kimliği `3151:5029`, model numarası 3114 olan Rampage Kaisel'e yazar. Firmware güncellemesi yapmaz. Bu resmî bir Rampage uygulaması değildir.

## Teşekkür

Klavyenin protokolü [monsgeek-akko-linux](https://github.com/echtzeit-solutions/monsgeek-akko-linux/blob/HEAD/docs/PROTOCOL.md) ve [FUN60-Driver](https://github.com/thatsdai00/FUN60-Driver) projelerinin yardımıyla çözüldü.
