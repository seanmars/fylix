---
default: patch
---

Files extracted from a RAR are checked against the checksums in the archive. On Windows 10 some RAR5 archives came out only partly, or with damaged files and no word (programs that then didn't start); those are extracted another way now, and if a file still doesn't match, Fylix says so and doesn't leave it behind (#1423)

<!-- zh-TW -->
從 RAR 解壓出的檔案會和壓縮檔裡的校驗碼比對。先前在 Windows 10 上部分 RAR5 壓縮檔只解出一部分，或解出壞檔卻沒有任何提示（例如程式打不開）；現在會改用另一種方式解壓，若仍不相符，Fylix 會告知且不留下壞檔（#1423）

<!-- zh-CN -->
从 RAR 解压出的文件会和压缩包里的校验码比对。此前在 Windows 10 上部分 RAR5 压缩包只解出一部分，或解出坏文件却没有任何提示（例如程序打不开）；现在会改用另一种方式解压，若仍不相符，Fylix 会告知且不留下坏文件（#1423）
