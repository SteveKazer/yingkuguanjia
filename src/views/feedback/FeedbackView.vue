<template>
  <div class="feedback-view">
    <n-card :bordered="false">
      <n-title>反馈</n-title>
      <n-form label-placement="top" style="margin-top: 20px">
        <n-form-item label="反馈类型">
          <n-select v-model:value="form.type" :options="typeOptions" />
        </n-form-item>
        <n-form-item label="内容">
          <n-input v-model:value="form.content" type="textarea" :rows="6" placeholder="请输入反馈内容" />
        </n-form-item>
        <n-button type="primary" @click="handleSubmit">提交反馈</n-button>
      </n-form>
    </n-card>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive } from "vue";
import { NCard, NTitle, NForm, NFormItem, NSelect, NInput, NButton, useMessage } from "naive-ui";

const message = useMessage();
const form = reactive({ type: "suggestion", content: "" });
const typeOptions = [
  { label: "Bug 报告", value: "bug" },
  { label: "功能建议", value: "suggestion" },
  { label: "问题咨询", value: "question" },
  { label: "其他", value: "other" },
];

function handleSubmit() {
  if (!form.content.trim()) {
    message.warning("请输入反馈内容");
    return;
  }
  message.success("反馈已提交，感谢您的支持！");
  form.content = "";
}
</script>
