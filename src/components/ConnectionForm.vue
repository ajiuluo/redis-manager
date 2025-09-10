<template>
  <n-form
    ref="ruleFormRef"
    style="max-width: 400px"
    :model="connection"
    :rules="rules"
    label-width="auto"
  >
    <n-form-item label="Host" path="host">
      <n-input v-model:value="connection.host" placeholder="127.0.0.1" />
    </n-form-item>

    <n-form-item label="Port" path="port">
      <n-input-number v-model:value="connection.port" placeholder="6379" />
    </n-form-item>

    <n-form-item label="Username" path="username">
      <n-input v-model:value="connection.username" placeholder="" />
    </n-form-item>

    <n-form-item label="Password" path="password">
      <n-input
        v-model:value="connection.password"
        type="password"
        show-password
      />
    </n-form-item>

    <n-form-item label="Connection Name" path="connectionName">
      <n-input v-model:value="connection.connectionName" placeholder="" />
    </n-form-item>

    <n-form-item label="Separator" path="separator">
      <n-input v-model:value="connection.separator" />
    </n-form-item>

    <n-form-item>
      <n-space>
        <n-button type="primary" @click="submitForm"> 提交 </n-button>
        <n-button @click="resetForm">重置</n-button>
      </n-space>
    </n-form-item>
  </n-form>
</template>

<script lang="ts" setup>
import { ref, reactive } from "vue";
import { type FormInst, type FormRules } from "naive-ui";
import type { Connection } from "../types/connection";

const defaultConnection: Connection = {
  host: "127.0.0.1",
  port: 6379,
  username: null,
  password: null,
  connectionName: null,
  separator: ":",
};
const props = defineProps<{
  conn?: Connection;
}>();

const connection = reactive<Connection>(props.conn || defaultConnection);

const emit = defineEmits<{
  (e: "submit", formData: Connection): void;
}>();

const ruleFormRef = ref<FormInst>();

const rules: FormRules = {
  host: [
    {
      required: true,
      message: "输入 host 不能为空",
      trigger: ["blur", "input"],
    },
    {
      pattern:
        /^(?:(?:[a-zA-Z0-9][-a-zA-Z0-9]{0,62}\.)+[a-zA-Z]{2,6}|(?:\d{1,3}\.){3}\d{1,3})$/,
      message: "请输入合法的 IP 或域名地址",
      trigger: "blur",
    },
  ],
  port: [
    {
      required: true,
      type: "number",
      message: "输入 port 不能为空",
      trigger: ["blur", "input"],
    },
  ],
};

const submitForm = async () => {
  if (!ruleFormRef.value) return;
  await ruleFormRef.value.validate((errors) => {
    if (!errors) {
      emit("submit", { ...connection });
    }
  });
};

const resetForm = () => {
  if (!ruleFormRef.value) return;
  ruleFormRef.value.restoreValidation();
  Object.assign(connection, { ...defaultConnection });
};
</script>
