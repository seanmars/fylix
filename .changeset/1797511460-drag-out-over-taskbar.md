---
default: patch
---

Dragging files out of Fylix over another program's taskbar button, to drop them in that program once it comes to the front, no longer drops nothing: the drag isn't handed back while the pointer is still on Fylix's edge, and when it does come back Fylix keeps following the pointer and hands the drag out again over the other program's window (#1261)

<!-- zh-TW -->
把檔案從 Fylix 拖到別的程式的工作列按鈕上、等它跳到前面再放下，不會再什麼都沒傳過去：游標還在 Fylix 視窗邊緣時不會交還給 Fylix；真的回到 Fylix 時，Fylix 會繼續跟著游標，到了別的程式視窗上再交出去（#1261）

<!-- zh-CN -->
把文件从 Fylix 拖到别的程序的任务栏按钮上、等它跳到前面再放下，不会再什么都没传过去：光标还在 Fylix 窗口边缘时不会交还给 Fylix；真的回到 Fylix 时，Fylix 会继续跟着光标，到了别的程序窗口上再交出去（#1261）
