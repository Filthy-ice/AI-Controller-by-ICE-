Change: CHG-014
Version: v0.1
Spec-Hash: 1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

# CHG-014 设计

## 编辑自动保存
- 单一全局调度器：`let castAutoSaveTimer = null; let castAutoSaving = false; let castAutoSaveAgain = false;`＋`function scheduleAutoSave()`——已有定时器则不重复排；castAutoSaving 中置 castAutoSaveAgain=true，保存完成后若 again 再排一轮。
- 触发口径：所有置脏入口统一在 setter 内调用 scheduleAutoSave()——setPeopleDirty/setEdgesDirty/setFacDirty/setItemsDirty 四个 setter＋两处 note 脏旗赋值点（castFacNoteDirty/castItemsNoteDirty=true 的每一处，grep `NoteDirty = true` 找全）。到点（800ms）执行 `if (castFile && (castDirty||castPeopleDirty||castEdgesDirty||castFacDirty||castFacNoteDirty||itemsDirty||castItemsNoteDirty)) saveCast()`。
- saveCast 本体不改（整套原子＋改前留底＋QCK-302 castBook 语义不动）；saveCast 入口/出口置 castAutoSaving。
- 守卫自查：实施后 grep 全部 `Dirty = true`/set*Dirty 调用点，逐一确认走调度器；只挂一处＝没修好。

## 保存反馈与失败处理
- syncCastSaveBtns（QCK-300 建）改造为 syncCastSaveStatus：不再控制按钮亮灭，改写状态区文案——干净态「已自动保存 hh:mm:ss」（取最近一次保存成功时间戳，新全局 castLastSavedAt）；脏态等待中「改动将自动保存」；失败「自动保存失败：<msg>（再编辑一次重试）」。状态文案落点：原 [data-castsave] 按钮位置改挂 `<span class="cast-save-status" data-caststatus="people|edges|fac|items">`（每面板一个，同文案）。
- 失败路径：saveCast 返回 false 时脏旗本就保留（现有实现），调度器不吞错、不无限自动重试（等下次编辑触发），避免失败风暴。

## 手动保存按钮移除与保存点保留
- index.html：删四处 [data-castsave] 按钮（people/edges/fac/items 面板头），原位换上 data-caststatus span；「还原」「保存点」按钮（snap/fsnap/isnap）原样保留。
- app.js onCastAct 'save' 分支保留（快捷键/菜单若引用不炸），但按钮入口消失；'revert' 语义不变＝loadCastFile(castFile) 从盘上重载。
- 自动保存成功后刷新 castLastSavedAt＋syncCastSaveStatus＋既有 cast_view 回填逻辑不动。

## 回归
- node --check app.js；脱敏单测（tests/chg014-logic.test.mjs）：调度纯函数抽出（如 autoSaveNext(castAutoSaving, again) → 是否再排）＋置脏聚合判断函数（是否该保存）两支；cargo test --offline --workspace；装载后目检（改一格→约 1 秒内状态变「已自动保存」、保存点/还原可用）。
