# QCK-309 CSP style-nonce 陷阱修复

## 背景
CHG-023 在 index.html 引入内联 <style>，Tauri codegen 为其向 CSP style-src 注入 nonce；按 CSP 规范 nonce 存在时 'unsafe-inline' 失效，导致全部经 innerHTML 写入的 inline style 属性被浏览器拦截：模型服务页统计卡进度条填充宽度（app.js statCard）、时间线/情感图舞台宽高、提示词编辑器工具条与预览 pane 布局失效。表现为占用条只剩灰轨道、提示词预览布局塌陷。重启与重嵌均无效（二进制嵌入正确，问题在 CSP 语义）。

## 需求
### REQ-001: index.html 去内联 style
index.html 不得含内联 <style> 元素；CHG-023 原 :7-38 块内容逐字外移至 style.css 末尾，选择器与声明不变。
### REQ-002: style.css 保留外移规则
style.css 必须保留外移块全部规则（#em-graph、#em-table 作用域视觉等价）。
### REQ-003: node 守卫挂静态入口
node 守卫：index.html 不含 `<style`、不含无 src 的内联 `<script>`；style.css 含 #em-graph 与 #em-table 锚点选择器。守卫挂静态入口，防任何后续编辑 reintroduce 内联 style/script。
### REQ-004: 不放宽 CSP 不改 JS/Rust
不放宽 CSP（不改 tauri.conf.json）、不改 app.js/dialog.js/Rust；inline style 属性机制恢复依赖 unsafe-inline 重新生效，不做逐点 CSSOM 改写。

## 验收
V-001 git diff 仅 index.html 删块＋style.css 追加＋守卫测试＋账本。
V-002 守卫三断言存在且通过。
V-003 node --test 全绿（基线 94＋新增）。
V-004（整机，装载单执行）rebuild+空闲门重启后 models 页三占用条出现彩色填充；时间线/情感图舞台尺寸正常；提示词预览 pane 布局正常。

## 风险
risk_assessment: 全部 false（单仓、前端静态资源外移、可逆、无业务语义变化）。
