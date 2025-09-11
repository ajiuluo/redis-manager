<template>
  <div class="key-value-editor">
    <!-- 空状态 -->
    <n-empty
      v-if="!keyData"
      :description="$t('redis.editor.selectKeyToEdit')"
      size="large"
    >
      <template #icon>
        <n-icon size="64"><DocumentText24Regular /></n-icon>
      </template>
      <template #extra>
        <n-text depth="3">{{ $t('redis.editor.selectKeyFromList') }}</n-text>
      </template>
    </n-empty>

    <!-- 编辑器主体 -->
    <div v-else class="editor-container">
      <!-- 键信息头部 -->
      <div class="key-info-header">
        <div class="key-info-row">
          <n-input
            :value="keyData.key"
            readonly
            type="text"
            class="key-input"
          >
            <template #prefix>
              <n-tag type="info" :bordered="false">KEY</n-tag>
            </template>
          </n-input>
          <n-input
            :value="keyData.ttl.toString()"
            readonly
            type="text"
            class="ttl-input"
          >
            <template #prefix>
              <n-tag type="warning" :bordered="false">TTL</n-tag>
            </template>
          </n-input>
        </div>
        
        <div class="key-actions">
          <n-space size="small">
            <n-button
              size="small"
              @click="$emit('refresh')"
              :loading="loading"
            >
              <template #icon>
                <n-icon><ArrowSync16Regular /></n-icon>
              </template>
              {{ $t('common.refresh') }}
            </n-button>
            <n-button
              size="small"
              type="error"
              @click="handleDelete"
              :loading="loading"
            >
              <template #icon>
                <n-icon><Delete16Regular /></n-icon>
              </template>
              {{ $t('common.delete') }}
            </n-button>
          </n-space>
        </div>
      </div>

      <!-- 值类型选择 -->
      <div class="value-type-selector">
        <n-space align="center">
          <n-text strong>{{ $t('redis.type') }}：</n-text>
          <n-select
            v-model:value="valueType"
            :options="valueTypeOptions"
            style="width: 120px"
            size="small"
            @update:value="handleValueTypeChange"
          />
          <n-text depth="3">{{ $t('redis.editor.detectedType') }}：{{ detectedType }}</n-text>
        </n-space>
      </div>

      <!-- 编辑器区域 -->
      <div class="editor-main">
        <!-- JSON 编辑器 -->
        <template v-if="valueType === 'json'">
          <div class="editor-wrapper">
            <VueMonacoEditor
              v-model:value="editableValue"
              language="json"
              theme="vs-dark"
              :options="editorOptions"
              @change="handleValueChange"
            />
          </div>
        </template>

        <!-- 文本编辑器 -->
        <template v-else-if="valueType === 'text'">
          <n-input
            v-model:value="editableValue"
            type="textarea"
            :rows="20"
            :placeholder="$t('redis.editor.enterTextContent')"
            @input="handleValueChange"
            class="text-editor"
          />
        </template>

        <!-- 二进制/十六进制编辑器 -->
        <template v-else-if="valueType === 'binary'">
          <div class="binary-editor">
            <n-tabs v-model:value="binaryViewMode" type="segment" size="small">
              <n-tab-pane name="hex" :tab="$t('redis.editor.hexadecimal')">
                <n-input
                  v-model:value="hexValue"
                  type="textarea"
                  :rows="15"
                  :placeholder="$t('redis.editor.hexContent')"
                  @input="handleHexChange"
                  class="hex-editor"
                />
              </n-tab-pane>
              <n-tab-pane name="base64" tab="Base64">
                <n-input
                  v-model:value="base64Value"
                  type="textarea"
                  :rows="15"
                  :placeholder="$t('redis.editor.base64Content')"
                  @input="handleBase64Change"
                  class="base64-editor"
                />
              </n-tab-pane>
            </n-tabs>
          </div>
        </template>

        <!-- ZSet 编辑器 -->
        <template v-else-if="valueType === 'zset'">
          <ZSetViewer
            :connection-id="keyData.connectionId"
            :database="keyData.database"
            :key-name="keyData.key"
          />
        </template>

        <!-- List 显示器 -->
        <template v-else-if="valueType === 'list'">
          <ListViewer
            v-if="keyData"
            :connection-id="keyData.connectionId"
            :database="keyData.database"
            :key-name="keyData.key"
          />
        </template>

        <!-- Set 显示器 -->
        <template v-else-if="valueType === 'set'">
          <SetViewer
            v-if="keyData"
            :connection-id="keyData.connectionId"
            :database="keyData.database"
            :key-name="keyData.key"
          />
        </template>

        <!-- Hash 显示器 -->
        <template v-else-if="valueType === 'hash'">
          <HashViewer
            v-if="keyData"
            :connection-id="keyData.connectionId"
            :database="keyData.database"
            :key-name="keyData.key"
          />
        </template>
      </div>

      <!-- 操作按钮 -->
      <div class="editor-footer">
        <n-space justify="space-between">
          <div class="value-stats">
            <n-text depth="3">
              {{ $t('redis.size') }}: {{ valueSize }} | 
              {{ $t('redis.editor.lineCount') }}: {{ lineCount }} |
              {{ $t('redis.editor.modified') }}: {{ isModified ? $t('common.yes') : $t('common.no') }}
            </n-text>
          </div>
          <n-space size="small">
            <n-button
              @click="resetValue"
              :disabled="!isModified || loading"
            >
              {{ $t('redis.editor.reset') }}
            </n-button>
            <n-button
              type="primary"
              @click="saveValue"
              :disabled="!isModified || loading"
              :loading="loading"
            >
              {{ $t('common.save') }}
            </n-button>
          </n-space>
        </n-space>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue'
import { useMessage, useDialog } from 'naive-ui'
import { useI18n } from 'vue-i18n'
import {
  DocumentText24Regular,
  ArrowSync16Regular,
  Delete16Regular
} from '@vicons/fluent'
import VueMonacoEditor from 'monaco-editor-vue3'
import ZSetViewer from './ZSetViewer.vue'
import ListViewer from './ListViewer.vue'
import SetViewer from './SetViewer.vue'
import HashViewer from './HashViewer.vue'

interface KeyData {
  key: string
  value: string
  ttl: number
  type: string
  connectionId: number
  database: number
}

interface Props {
  keyData: KeyData | null
  loading?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  loading: false
})

const emit = defineEmits<{
  save: [key: string, value: string]
  delete: [key: string]
  refresh: []
}>()

const { t } = useI18n()
const message = useMessage()
const dialog = useDialog()

// 状态管理
const editableValue = ref('')
const originalValue = ref('')
const valueType = ref<'json' | 'text' | 'binary' | 'zset' | 'list' | 'set' | 'hash'>('text')
const binaryViewMode = ref<'hex' | 'base64'>('hex')
const hexValue = ref('')
const base64Value = ref('')

// 计算属性
const valueTypeOptions = computed(() => [
  { label: t('redis.types.json'), value: 'json' },
  { label: t('redis.editor.textEditor'), value: 'text' },
  { label: t('redis.editor.hexEditor'), value: 'binary' },
  { label: t('redis.types.zset'), value: 'zset' },
  { label: t('redis.types.list'), value: 'list' },
  { label: t('redis.types.set'), value: 'set' },
  { label: t('redis.types.hash'), value: 'hash' }
])

const detectedType = computed(() => {
  if (!props.keyData?.value) return t('redis.editor.unknown')
  
  // 根据后端返回的类型直接判断
  const keyType = props.keyData.type?.toLowerCase()
  switch (keyType) {
    case 'zset':
      return t('redis.types.zset')
    case 'set':
      return t('redis.types.set')
    case 'list':
      return t('redis.types.list')
    case 'hash':
      return t('redis.types.hash')
    case 'string':
      // 对于string类型，进一步判断内容格式
      try {
        JSON.parse(props.keyData.value)
        return t('redis.types.json')
      } catch {
        const value = props.keyData.value
        if (/^[0-9a-fA-F\s]+$/.test(value) || /^[A-Za-z0-9+/=]+$/.test(value)) {
          return t('redis.editor.binary')
        }
        return t('redis.types.string')
      }
    default:
      return keyType || t('redis.editor.unknown')
  }
})

const valueSize = computed(() => {
  if (!editableValue.value) return '0 B'
  const bytes = new Blob([editableValue.value]).size
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
})

const lineCount = computed(() => {
  return editableValue.value.split('\n').length
})

const isModified = computed(() => {
  return editableValue.value !== originalValue.value
})

const editorOptions = {
  automaticLayout: true,
  minimap: { enabled: false },
  scrollBeyondLastLine: false,
  wordWrap: 'on' as const,
  fontSize: 14,
  lineNumbers: 'on' as const,
  theme: 'vs-dark'
}

// 方法
const initializeValue = () => {
  if (!props.keyData) {
    editableValue.value = ''
    originalValue.value = ''
    return
  }

  const value = props.keyData.value
  const keyType = props.keyData.type?.toLowerCase()
  originalValue.value = value
  
  // 根据后端返回的类型设置显示模式
  switch (keyType) {
    case 'zset':
      valueType.value = 'zset'
      editableValue.value = value
      break
    case 'list':
      valueType.value = 'list'
      editableValue.value = value
      break
    case 'set':
      valueType.value = 'set'
      editableValue.value = value
      break
    case 'hash':
      valueType.value = 'hash'
      editableValue.value = value
      break
    case 'string':
    default:
      // 对于string类型或未知类型，根据内容进一步判断
      if (detectedType.value === t('redis.types.json')) {
        valueType.value = 'json'
        try {
          editableValue.value = JSON.stringify(JSON.parse(value), null, 2)
        } catch {
          editableValue.value = value
        }
      } else if (detectedType.value === t('redis.editor.binary')) {
        valueType.value = 'binary'
        editableValue.value = value
        updateBinaryViews(value)
      } else {
        valueType.value = 'text'
        editableValue.value = value
      }
      break
  }
}

const handleValueTypeChange = () => {
  if (!props.keyData) return
  
  const rawValue = originalValue.value
  
  switch (valueType.value) {
    case 'json':
      try {
        editableValue.value = JSON.stringify(JSON.parse(rawValue), null, 2)
      } catch {
        editableValue.value = rawValue
        message.warning(t('redis.editor.jsonParseWarning'))
      }
      break
    case 'text':
      editableValue.value = rawValue
      break
    case 'binary':
      editableValue.value = rawValue
      updateBinaryViews(rawValue)
      break
    case 'zset':
    case 'list':
    case 'set':
    case 'hash':
      // 这些类型不需要处理editableValue，由专门组件处理
      editableValue.value = rawValue
      break
  }
}

const updateBinaryViews = (value: string) => {
  try {
    // 尝试解析为十六进制
    hexValue.value = value
    // 尝试转换为base64
    base64Value.value = btoa(value)
  } catch (error) {
    hexValue.value = value
    base64Value.value = value
  }
}

const handleValueChange = () => {
  // 值改变时的处理逻辑
}

const handleHexChange = () => {
  try {
    // 十六进制转换逻辑
    editableValue.value = hexValue.value
  } catch (error) {
    message.error(t('redis.editor.hexFormatError'))
  }
}

const handleBase64Change = () => {
  try {
    // Base64转换逻辑
    editableValue.value = atob(base64Value.value)
    hexValue.value = editableValue.value
  } catch (error) {
    message.error(t('redis.editor.base64FormatError'))
  }
}

const resetValue = () => {
  editableValue.value = originalValue.value
  if (valueType.value === 'binary') {
    updateBinaryViews(originalValue.value)
  }
}

const saveValue = async () => {
  if (!props.keyData || !isModified.value) return

  let valueToSave = editableValue.value

  // JSON格式化验证
  if (valueType.value === 'json') {
    try {
      JSON.parse(valueToSave)
    } catch (error) {
      message.error(t('redis.editor.jsonInvalid'))
      return
    }
  }

  emit('save', props.keyData.key, valueToSave)
}

const handleDelete = () => {
  if (!props.keyData) return

  dialog.warning({
    title: t('redis.confirmDeleteKey'),
    content: t('redis.confirmDeleteKeyMessage', { key: props.keyData.key }),
    positiveText: t('common.delete'),
    negativeText: t('common.cancel'),
    onPositiveClick: () => {
      emit('delete', props.keyData!.key)
    }
  })
}

// 监听器
watch(() => props.keyData, () => {
  nextTick(() => {
    initializeValue()
  })
}, { immediate: true, deep: true })
</script>

<style scoped>
.key-value-editor {
  height: 100%;
  display: flex;
  flex-direction: column;
  background-color: var(--n-card-color);
}

.editor-container {
  height: 100%;
  display: flex;
  flex-direction: column;
  padding: 16px;
  gap: 16px;
}

.key-info-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 16px;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--n-border-color);
}

.key-info-row {
  display: flex;
  gap: 12px;
  flex: 1;
}

.key-input {
  flex: 2;
}

.ttl-input {
  flex: 1;
  max-width: 200px;
}

.value-type-selector {
  padding: 12px;
  background-color: var(--n-modal-color);
  border-radius: 6px;
  border: 1px solid var(--n-border-color);
}

.editor-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.editor-wrapper {
  flex: 1;
  border: 1px solid var(--n-border-color);
  border-radius: 6px;
  overflow: hidden;
}

.text-editor {
  height: 100%;
}

.binary-editor {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.hex-editor,
.base64-editor {
  font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
  font-size: 13px;
}

.editor-footer {
  padding-top: 16px;
  border-top: 1px solid var(--n-border-color);
  flex-shrink: 0;
}

.value-stats {
  display: flex;
  align-items: center;
}

/* Monaco编辑器样式调整 */
:deep(.monaco-editor) {
  border-radius: 6px;
}

/* 标签样式 */
:deep(.n-tag) {
  margin-right: 8px;
  font-weight: 600;
}

/* 空状态样式 */
:deep(.n-empty) {
  height: 100%;
  display: flex;
  flex-direction: column;
  justify-content: center;
}

/* 选项卡样式 */
:deep(.n-tabs .n-tab-pane) {
  height: 100%;
  display: flex;
  flex-direction: column;
}

/* 响应式设计 */
@media (max-width: 768px) {
  .key-info-header {
    flex-direction: column;
    align-items: stretch;
  }
  
  .key-info-row {
    flex-direction: column;
  }
  
  .ttl-input {
    max-width: none;
  }
}

/* 数据查看器样式 */
.data-viewer {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.data-viewer :deep(.n-card) {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.data-viewer :deep(.n-card__content) {
  flex: 1;
  padding: 8px;
  display: flex;
  flex-direction: column;
}

.data-viewer :deep(.monaco-editor) {
  height: 100% !important;
  min-height: 300px;
}
</style>