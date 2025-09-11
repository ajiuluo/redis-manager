<template>
  <n-form
    ref="ruleFormRef"
    style="max-width: 400px"
    :model="connection"
    :rules="rules"
    label-width="auto"
  >
    <n-form-item :label="$t('connection.host')" path="host">
      <n-input v-model:value="connection.host" placeholder="127.0.0.1" />
    </n-form-item>

    <n-form-item :label="$t('connection.port')" path="port">
      <n-input-number v-model:value="connection.port" placeholder="6379" />
    </n-form-item>

    <n-form-item :label="$t('connection.username')" path="username">
      <n-input v-model:value="connection.username" :placeholder="$t('connection.username')" />
    </n-form-item>

    <n-form-item :label="$t('connection.password')" path="password">
      <n-input
        v-model:value="connection.password"
        type="password"
        show-password
        :placeholder="$t('connection.password')"
      />
    </n-form-item>

    <n-form-item :label="$t('connection.connectionName')" path="connectionName">
      <n-input v-model:value="connection.connectionName" :placeholder="$t('connection.connectionName')" />
    </n-form-item>

    <n-form-item :label="$t('connection.separator')" path="separator">
      <n-input v-model:value="connection.separator" :placeholder="$t('help.separatorTip')" />
    </n-form-item>

    <n-form-item>
      <n-space>
        <n-button type="primary" @click="submitForm">{{ $t('common.confirm') }}</n-button>
        <n-button @click="resetForm">{{ $t('common.reset') }}</n-button>
      </n-space>
    </n-form-item>
  </n-form>
</template>

<script lang="ts" setup>
import { ref, reactive, computed } from "vue";
import { type FormInst, type FormRules } from "naive-ui";
import { useI18n } from "vue-i18n";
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

const { t } = useI18n();
const ruleFormRef = ref<FormInst>();

const rules = computed<FormRules>(() => ({
  host: [
    {
      required: true,
      message: t('connection.hostRequired'),
      trigger: ["blur", "input"],
    },
    {
      pattern:
        /^(?:(?:[a-zA-Z0-9][-a-zA-Z0-9]{0,62}\.)+[a-zA-Z]{2,6}|(?:\d{1,3}\.){3}\d{1,3})$/,
      message: t('connection.hostInvalid'),
      trigger: "blur",
    },
  ],
  port: [
    {
      required: true,
      type: "number",
      message: t('connection.portRequired'),
      trigger: ["blur", "input"],
    },
  ],
}));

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
