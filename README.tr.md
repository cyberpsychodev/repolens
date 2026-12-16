# RepoLens · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/repolens/releases/latest/download/repolens-windows-x64.zip), ZIP dosyasını çıkar ve **repolens.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

Cargo.lock dosyasını pencereye bırak. Örnek projede **math** paketini seç ve **Used by** düğmesine bas. Doğrudan bağımlı beş paket görünür. **Export DOT** tüm çözümlenmiş grafiği kaydeder.

![RepoLens örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\repolens-cli.exe examples\studio.lock
```

[Kaynak koddan derleme ve ayrıntılar](README.md)
