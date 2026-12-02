<template>
  <div
    class="std-layout settings"
    style="
      font-size: 28px;
      font-family: XNSFengTangHaiYanWei;
      flex-direction: column;
      align-items: flex-start;
      justify-content: flex-start;
    "
  >
    <label id="title" style="font-size: 37px">设置</label>
  </div>
</template>
<style scoped>
.settings {
  margin-right: 20px;
  gap: 10px;
}
.settings div:not(#title) {
  font-family: "Cascadia Mono", "XNSFengTangHaiYanWei", monospace;
  font-size: 18px;
  background-color: transparent;
  border-radius: 15px;
  padding: 10px;
  width: 100%;
}
.settings div:not(#title):hover {
  background-color: #333333;
}
.settings div input {
  margin-left: auto;
}
</style>
