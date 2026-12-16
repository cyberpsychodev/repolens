# RepoLens · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/repolens/releases/latest/download/repolens-windows-x64.zip), ZIP dosyasını çıkar ve **repolens.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

Cargo.lock dosyasını pencereye bırak. Örnek projede **math** paketini seç ve **Used by** düğmesine bas. Doğrudan bağımlı beş paket görünür. **Export DOT** tüm çözümlenmiş grafiği kaydeder.

![RepoLens örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\repolens-cli.exe examples\studio.lock
```

[Kaynak koddan derleme ve ayrıntılar](README.md)

## v0.2.0 · Audit · Path finder

Masaüstü uygulamasında sekmeleri kullan veya doğrudan aç [`--analysis`](docs/analysis.png) / [`--tools`](docs/tools.png).

1. En çok kullanılanlar
2. En çok bağımlılığı olanlar
3. Yaprak paketler
4. Kök paketler
5. Tekrarlanan paket adları
6. Oturumluk sabitleme
7. Dolaylı etkilenenler
8. En kısa bağımlılık yolu
9. Yolu kopyalama
10. TSV denetim raporu
