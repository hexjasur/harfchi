# Harfchi

Yangi o'zbek lotin alifbosida odatdagi klaviaturada tez yozish uchun Windows treyida turadigan kichik ilova. Rust, Win32 API, tashqi dasturlarsiz.

| Yozasiz | Chiqadi |
|---|---|
| `sh` `Sh` | `ş` `Ş` |
| `ch` `Ch` | `ç` `Ç` |
| `o'` `O'` | `ö` `Ö` |
| `g'` `G'` | `ğ` `Ğ` |

- **Backspace** o'girishdan darhol keyin bosilsa, asl harflar qaytadi: `Ish` + `oq` kerak bo'lsa, `sh` dan keyin Backspace.
- **Ctrl+Alt+U** yoki treydagi belgini bosish: yoqish / o'chirish.
- VS Code, Cursor, JetBrains va terminallarda o'zi jim turadi. Ro'yxat: treydagi menyu → "Istisnolar ro'yxati".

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
