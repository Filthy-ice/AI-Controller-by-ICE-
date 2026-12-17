Change: QCK-024
Version: v0.1
Spec-Hash: d9d276eef4f0725dad9950a03bcd710a24a283093d1631a4d9a793d43e70acb9

# QCK-024 Design

## REQ-001/002 实现与验证
- `app.js` `onNvButton` 的 `detail_volume` 分支：
  - `const vols = Array.isArray(nvDetail && nvDetail.plan_volumes) ? nvDetail.plan_volumes : [];`
  - `!vols.length` → `confirmBox('还没有分卷', '…点确定改用「细化章节计划…」（按总章数往后排 10 章，不需要分卷）；点取消先去「全书计划…」加分卷。')`；确定 `await startNovelJob('plan_extend', { ...nvSrv() })`；然后 return。
  - 非空 → formBox('细化本卷', [{key:'vol_idx', label:'哪一卷', type:'select', value:'1', options: vols.map((v,i)=>({value:String(i+1), label:`第${i+1}卷（第${v.start}-${v.end}章）：${(v.content||'').slice(0,30)}`}))}, overwrite, thicken]) → 照旧 startNovelJob('detail_volume', {...})。
## REQ-003 实现与验证
- `n05.rs novel_detail_volume` 无卷报错加「没有分卷时请改用「细化章节计划…」」；`node --check` + cargo test。
