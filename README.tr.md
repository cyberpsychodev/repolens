# RepoLens · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/repolens/releases/latest/download/repolens-windows-x64.zip), ZIP dosyasını çıkar ve **repolens.exe** dosyasını aç. Windows sürümü imzasızdır ve OpenGL destekli bir ekran kartı sürücüsü gerektirir.

Cargo.lock dosyasını pencereye bırak. Örnek projede **math** paketini seç ve **Used by** düğmesine bas. Doğrudan bağımlı beş paket görünür. **Export DOT** tüm çözümlenmiş grafiği kaydeder.

![RepoLens örnek görünüm](docs/preview.png)

PowerShell üzerinden örneği çalıştırmak için çıkarılan klasörde şu komutu kullan.

```powershell
.\repolens-cli.exe examples\studio.lock
```

[Kaynak koddan derleme ve ayrıntılar](README.md)

## Karşılaştırma · v0.2.2

**Compare** sekmesinde iki paket seç. Kategori kartlarıyla filtrele, önemli satırları yıldızla ve CSV veya Markdown olarak dışa aktar. Çubukların ölçeği satıra özeldir. Sağda B ile A arasındaki fark ve A’nın mutlak değerine göre yüzde değişim gösterilir.

![Karşılaştırma](docs/compare.png)

[30 ölçüm ve 20 karşılaştırma işlevi](docs/checks.md) · Testleri `cargo test --locked` ile çalıştırabilirsin.

    repolens-cli --compare examples/studio.lock 1 2

Komutun sonuna ölçüm numarası ve üst sınır ekleyebilirsin. B değeri sınırı aşarsa veya tanımsızsa komut hata kodu döndürür. Numaralar 1’den başlar.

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
