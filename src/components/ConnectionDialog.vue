<template>
  <n-modal
    v-model:show="visible"
    :title="title"
    preset="card"
    :style="{ width: '500px' }"
    :mask-closable="false"
    :close-on-esc="false"
    transform-origin="center"
  >
    <template #header>
      <n-space align="center">
        <n-icon size="20" color="var(--n-primary-color)">
          <Database20Regular />
        </n-icon>
        <span>{{ title }}</span>
      </n-space>
    </template>

    <n-form
      ref="formRef"
      :model="formData"
      :rules="rules"
      label-placement="left"
      label-width="100px"
      require-mark-placement="right-hanging"
    >
      <n-form-item :label="$t('connection.connectionName')" path="connectionName">
        <n-input
          v-model:value="formData.connectionName"
          :placeholder="$t('help.connectionNameTip')"
          clearable
        />
      </n-form-item>

      <n-form-item :label="$t('connection.host')" path="host" required>
        <n-input
          v-model:value="formData.host"
          :placeholder="$t('help.hostTip')"
          clearable
        />
      </n-form-item>

      <n-form-item :label="$t('connection.port')" path="port" required>
        <n-input-number
          v-model:value="formData.port"
          :min="1"
          :max="65535"
          placeholder="6379"
          class="full-width"
        />
      </n-form-item>

      <n-form-item :label="$t('connection.username')" path="username">
        <n-input
          v-model:value="formData.username"
          :placeholder="$t('connection.username') + '（可选）'"
          clearable
        />
      </n-form-item>

      <n-form-item :label="$t('connection.password')" path="password">
        <n-input
          v-model:value="formData.password"
          type="password"
          :placeholder="$t('connection.password') + '（可选）'"
          show-password-on="mousedown"
          clearable
        />
      </n-form-item>

      <n-form-item :label="$t('connection.separator')" path="separator">
        <n-input
          v-model:value="formData.separator"
          :placeholder="$t('help.separatorTip')"
          clearable
        />
      </n-form-item>

      <!-- 高级设置 -->
      <n-collapse>
        <n-collapse-item :title="$t('connection.advancedSettings')" name="advanced">
          <n-form-item :label="$t('connection.timeout')">
            <n-input-number
              v-model:value="formData.timeout"
              :min="1000"
              :max="30000"
              placeholder="5000"
              class="full-width"
            >
              <template #suffix>ms</template>
            </n-input-number>
          </n-form-item>

          <n-form-item :label="$t('connection.ssl')">
            <n-switch v-model:value="formData.ssl" />
          </n-form-item>

          <n-form-item v-if="formData.ssl" label="验证证书">
            <n-switch v-model:value="formData.verifyCert" />
          </n-form-item>
        </n-collapse-item>
      </n-collapse>
    </n-form>

    <template #action>
      <n-space justify="end">
        <n-button @click="handleCancel" :disabled="loading">
          {{ $t('common.cancel') }}
        </n-button>
        <n-button
          type="info"
          @click="handleTest"
          :loading="testing"
          :disabled="loading"
        >
          <template #icon>
            <n-icon><PlugConnected20Regular /></n-icon>
          </template>
          {{ $t('connection.testConnection') }}
        </n-button>
        <n-button
          type="primary"
          @click="handleSubmit"
          :loading="loading"
          :disabled="testing"
        >
          <template #icon>
            <n-icon><Save20Regular /></n-icon>
          </template>
          {{ submitText }}
        </n-button>
      </n-space>
    </template>
  </n-modal>
</template>

<script setup lang="ts">
import { ref, computed, watch, reactive, nextTick } from 'vue'
import { useMessage } from 'naive-ui'
import { useI18n } from 'vue-i18n'
import type { FormInst, FormRules } from 'naive-ui'
import {
  Database20Regular,
  PlugConnected20Regular,
  Save20Regular
} from '@vicons/fluent'
import type { Connection } from '../types/connection'
import connectionApi from '../api/connection'

interface Props {
  show: boolean
  connection?: Connection | null
  mode: 'create' | 'edit'
  loading?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  connection: null,
  loading: false
})

const emit = defineEmits<{
  'update:show': [show: boolean]
  submit: [connection: Connection]
}>()

const { t } = useI18n()
const message = useMessage()
const formRef = ref<FormInst | null>(null)
const testing = ref(false)

// 计算属性
const visible = computed({
  get: () => props.show,
  set: (value) => emit('update:show', value)
})

const title = computed(() => 
  props.mode === 'create' ? t('connection.newConnection') : t('connection.editConnection')
)

const submitText = computed(() => 
  props.mode === 'create' ? t('common.create') : t('common.save')
)

// 表单数据
const defaultFormData = (): Connection => ({
  connectionName: '',
  host: 'localhost',
  port: 6379,
  username: '',
  password: '',
  separator: ':',
  timeout: 5000,
  ssl: false,
  verifyCert: true
})

const formData = reactive<Connection>(defaultFormData())

// 表单验证规则
const rules = computed<FormRules>(() => ({
  host: [
    {
      required: true,
      message: t('connection.hostRequired'),
      trigger: ['input', 'blur']
    },
    {
      pattern: /^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$|^[a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?(\.[a-zA-Z0-9]([a-zA-Z0-9\-]{0,61}[a-zA-Z0-9])?)*$/,
      message: t('connection.hostInvalid'),
      trigger: ['blur']
    }
  ],
  port: [
    {
      required: true,
      type: 'number',
      message: t('connection.portRequired'),
      trigger: ['input', 'blur']
    },
    {
      type: 'number',
      min: 1,
      max: 65535,
      message: t('connection.portRangeInvalid'),
      trigger: ['input', 'blur']
    }
  ],
  separator: [
    {
      max: 5,
      message: t('connection.separatorTooLong'),
      trigger: ['input', 'blur']
    }
  ]
}))

// 方法
const resetForm = () => {
  Object.assign(formData, defaultFormData())
}

const loadFormData = () => {
  if (props.connection && props.mode === 'edit') {
    Object.assign(formData, {
      ...defaultFormData(),
      ...props.connection
    })
  } else {
    resetForm()
  }
}

const handleCancel = () => {
  visible.value = false
}

const handleTest = async () => {
  if (!formRef.value) return

  try {
    await formRef.value.validate((errors) => {
      if (errors) {
        message.error(t('errors.invalidInput'))
        return
      }
    })

    testing.value = true
    
    try {
      await connectionApi.testConnection(formData)
      message.success(t('connection.connectionSuccess'))
    } catch (error) {
      message.error(t('connection.connectionFailed'))
      throw error
    } finally {
      testing.value = false
    }
  } catch (error) {
    message.error(t('connection.connectionFailed'))
    console.error('Connection test failed:', error)
  } finally {
    testing.value = false
  }
}

const handleSubmit = async () => {
  if (!formRef.value) return

  try {
    await formRef.value.validate((errors) => {
      if (errors) {
        message.error(t('errors.invalidInput'))
        return
      }
    })

    // 处理数据
    const submitData: Connection = {
      ...formData,
      // 清理空字符串
      connectionName: formData.connectionName?.trim() || undefined,
      username: formData.username?.trim() || undefined,
      password: formData.password?.trim() || undefined,
      separator: formData.separator?.trim() || ':'
    }

    emit('submit', submitData)
  } catch (error) {
    message.error(t('errors.invalidInput'))
    console.error('Submit failed:', error)
  }
}

// 监听器
watch(() => props.show, (show) => {
  if (show) {
    nextTick(() => {
      loadFormData()
    })
  }
})

watch(() => props.connection, () => {
  if (props.show) {
    loadFormData()
  }
}, { deep: true })
</script>

<style scoped>
.full-width {
  width: 100%;
}

/* 表单样式优化 */
:deep(.n-form-item-label) {
  font-weight: 500;
}

:deep(.n-input-number) {
  width: 100%;
}

/* 折叠面板样式 */
:deep(.n-collapse) {
  margin-top: 16px;
  border: 1px solid var(--n-border-color);
  border-radius: 6px;
}

:deep(.n-collapse-item__header) {
  padding: 12px 16px;
  font-weight: 500;
}

:deep(.n-collapse-item__content-wrapper) {
  border-top: 1px solid var(--n-border-color);
}

:deep(.n-collapse-item__content) {
  padding: 16px;
}

/* 模态框样式 */
:deep(.n-card) {
  max-height: 90vh;
  overflow-y: auto;
}

:deep(.n-card__content) {
  max-height: 60vh;
  overflow-y: auto;
}

/* 响应式设计 */
@media (max-width: 768px) {
  :deep(.n-modal) {
    margin: 16px;
    width: calc(100% - 32px) !important;
  }
  
  :deep(.n-form) {
    padding: 0;
  }
  
  :deep(.n-form-item) {
    margin-bottom: 20px;
  }
}

/* 滚动条样式 */
:deep(.n-card__content)::-webkit-scrollbar {
  width: 6px;
}

:deep(.n-card__content)::-webkit-scrollbar-track {
  background: transparent;
}

:deep(.n-card__content)::-webkit-scrollbar-thumb {
  background-color: var(--n-scrollbar-color);
  border-radius: 3px;
}

:deep(.n-card__content)::-webkit-scrollbar-thumb:hover {
  background-color: var(--n-scrollbar-color-hover);
}
</style>