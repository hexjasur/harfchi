<div align="center">

<img src="docs/banner.png" alt="Harfchi: sh → ş, ch → ç, o' → ö, g' → ğ" width="100%">

[![Release](https://img.shields.io/github/v/release/hexjasur/harfchi?style=for-the-badge&color=4f46e5)](https://github.com/hexjasur/harfchi/releases/latest)
[![Build](https://img.shields.io/github/actions/workflow/status/hexjasur/harfchi/build.yml?style=for-the-badge)](https://github.com/hexjasur/harfchi/actions/workflows/build.yml)
![Rust](https://img.shields.io/badge/Rust-Win32-b7410e?style=for-the-badge&logo=rust)
[![MIT](https://img.shields.io/badge/license-MIT-2ea44f?style=for-the-badge)](LICENSE)

**[⬇️ Windows uchun yuklab olish](https://github.com/hexjasur/harfchi/releases/latest)**

</div>

Yangi o'zbek lotin alifbosida odatdagi klaviaturada tez yozish uchun Windows treyida turadigan kichik ilova. Rust, Win32 API, tashqi dasturlarsiz.

## Qanday ishlaydi

<div align="center"><img src="docs/demo.gif" alt="Bloknotda yozilayotgan matn yangi harflarga o'girilmoqda" width="746"></div>

## Yengil

| Fayl hajmi | Xotira (working set) | Xususiy xotira |
|---|---|---|
| 145 KB | 9.8 MB | 1.8 MB |

<sub>0.1.0 versiya; xotira Windows Server 2022 da qisqa sinov paytida o'lchangan.</sub>

## Imkoniyatlar

| Yozasiz | Chiqadi |
|---|---|
| `sh` `Sh` | `ş` `Ş` |
| `ch` `Ch` | `ç` `Ç` |
| `o'` `O'` | `ö` `Ö` |
| `g'` `G'` | `ğ` `Ğ` |

- **Backspace** o'girishdan darhol keyin bosilsa, asl harflar qaytadi: `Ish` + `oq` kerak bo'lsa, `sh` dan keyin Backspace.
- **Ctrl+Alt+U** yoki treydagi belgini bosish: yoqish / o'chirish.
- VS Code, Cursor, JetBrains, terminallar va brauzerlarda (Chrome, Edge, Firefox, Brave, Opera, Yandex) o'zi jim turadi. Ro'yxat: treydagi menyu → "Istisnolar ro'yxati".

<div align="center"><img src="docs/menu.png" alt="Treydagi menyu" width="520"></div>

## O'rnatish

1. [Oxirgi release](https://github.com/hexjasur/harfchi/releases/latest) dan `harfchi.exe` ni yuklab, doimiy papkaga qo'ying (masalan `C:\Tools\Harfchi`).
2. Bir marta ishga tushiring. U o'zini Windows avtoyuklashiga qo'shadi (menyudan o'chirsa bo'ladi).

O'chirib tashlash: menyuda avtoyuklash belgisini olib, "Chiqish" ni bosing va faylni o'chiring.

## Maxfiylik

Ilova klaviatura ilgagi (keyboard hook) orqali ishlaydi. Xotirada faqat oxirgi bitta-ikkita belgi turadi; yozganlaringiz saqlanmaydi va tarmoqqa hech narsa yuborilmaydi. Kodda buni tekshirish mumkin: `src/app/hook.rs`.

## Cheklovlar

- Administrator huquqi bilan ochilgan oynalarda ishlamaydi (Windows ruxsat bermaydi).
- Imzolanmagan `.exe` uchun SmartScreen yoki antivirus ogohlantirishi mumkin.
- Apostrof "dead key" bo'lgan joylashuvlarda (US-International) `o'` va `g'` o'girilmaydi.

## Yig'ish

```bash
cargo test                # o'girish mantig'i, istalgan tizimda
cargo build --release     # Windows'da
```

Uchdan-uchga sinov (Windows): `harfchi.exe` ni ishga tushirib, `cargo run --release --example e2e`.

## Litsenziya

MIT
