---
default: patch
---

Deleting a folder with many subfolders for good, such as `node_modules`, is several times faster on an SSD, and no longer keeps the drive so busy that other programs stall: Fylix deletes on as many threads as the drive keeps up with, in Windows' background mode (#1032)

<!-- zh-TW -->
在 SSD 上永久刪除有很多子資料夾的資料夾（例如 `node_modules`）快了好幾倍，也不會再讓磁碟忙到其他程式卡住：Fylix 只用磁碟跟得上的執行緒數量，並以 Windows 的背景模式刪除（#1032）

<!-- zh-CN -->
在固态硬盘上永久删除有很多子文件夹的文件夹（例如 `node_modules`）快了好几倍，也不会再让磁盘忙到其他程序卡住：Fylix 只用磁盘跟得上的线程数量，并以 Windows 的后台模式删除（#1032）
