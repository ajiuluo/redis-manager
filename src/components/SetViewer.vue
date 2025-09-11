<template>
  <div class="set-viewer">
    <div class="set-header">
      <n-space justify="space-between" align="center">
        <div class="set-info">
          <n-tag type="info" size="small">Set</n-tag>
          <span class="key-name">{{ keyName }}</span>
          <n-tag size="small">{{ totalCount }} {{ $t('redis.set.memberCount') }}</n-tag>
        </div>
        <div class="set-actions">
          <n-button size="small" type="primary" @click="handleAddMember">
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            {{ $t('redis.set.addMember') }}
          </n-button>
          <!-- <n-button size="small" @click="refreshData">
            <template #icon>
              <n-icon><ArrowSync16Regular /></n-icon>
            </template>
            刷新
          </n-button> -->
        </div>
      </n-space>
    </div>

    <div class="set-content">
      <n-spin :show="loading">
        <n-empty v-if="!members.length && !loading" :description="$t('redis.set.emptySet')" />
        <n-data-table
          v-else
          :columns="columns"
          :data="members"
          :bordered="false"
          :single-line="false"
          size="small"
          max-height="400px"
          virtual-scroll
        />
      </n-spin>
    </div>

    <!-- 添加成员对话框 -->
    <n-modal v-model:show="showAddDialog" preset="dialog" :title="$t('redis.set.addMember')">
      <template #default>
        <n-form
          ref="addFormRef"
          :model="addForm"
          :rules="addFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.set.memberValue')" path="value">
            <n-input
              v-model:value="addForm.value"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.set.enterMemberValue')"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showAddDialog = false">{{ $t('common.cancel') }}</n-button>
          <n-button type="primary" @click="handleConfirmAdd" :loading="adding">
            {{ $t('common.confirm') }}
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 编辑成员对话框 -->
    <n-modal v-model:show="showEditDialog" preset="dialog" :title="$t('redis.set.editMember')">
      <template #default>
        <n-form
          ref="editFormRef"
          :model="editForm"
          :rules="editFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item :label="$t('redis.set.originalValue')">
            <n-input :value="editForm.oldValue" readonly />
          </n-form-item>
          <n-form-item :label="$t('redis.set.newValue')" path="newValue">
            <n-input
              v-model:value="editForm.newValue"
              type="textarea"
              :rows="3"
              :placeholder="$t('redis.set.enterNewMemberValue')"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showEditDialog = false">{{ $t('common.cancel') }}</n-button>
          <n-button type="primary" @click="handleConfirmEdit" :loading="editing">
            {{ $t('common.confirm') }}
          </n-button>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted, watch, h } from 'vue'
import { useMessage, useDialog, type FormInst, type DataTableColumns } from 'naive-ui'
import { useI18n } from 'vue-i18n'
import {
  Add16Regular,
  Edit16Regular,
  Delete16Regular
} from '@vicons/fluent'
import redisApi from '../api/redis'

interface Props {
  connectionId: number
  database: number
  keyName: string
}

interface SetMember {
  value: string
}

const props = defineProps<Props>()

const { t } = useI18n()
const message = useMessage()
const dialog = useDialog()

// 状态管理
const loading = ref(false)
const adding = ref(false)
const editing = ref(false)
const members = ref<SetMember[]>([])
const totalCount = ref(0)

// 对话框状态
const showAddDialog = ref(false)
const showEditDialog = ref(false)
const addFormRef = ref<FormInst>()
const editFormRef = ref<FormInst>()

// 表单数据
const addForm = reactive({
  value: ''
})

const editForm = reactive({
  oldValue: '',
  newValue: ''
})

// 表单验证规则
const addFormRules = computed(() => ({
  value: {
    required: true,
    message: t('redis.set.memberValueRequired'),
    trigger: 'blur'
  }
}))

const editFormRules = computed(() => ({
  newValue: {
    required: true,
    message: t('redis.set.newMemberValueRequired'),
    trigger: 'blur'
  }
}))

// 表格列定义
const columns = computed<DataTableColumns<SetMember>>(() => [
  {
    title: t('redis.set.memberValue'),
    key: 'value',
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: t('common.actions'),
    key: 'actions',
    width: 120,
    render: (row: SetMember) => {
      return h('div', { style: 'display: flex; gap: 8px; justify-content: center;' }, [
        h('n-button', {
          size: 'small',
          type: 'primary',
          onClick: () => handleEditMember(row)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Edit16Regular) })
          ]
        }),
        h('n-button', {
          size: 'small',
          type: 'error',
          onClick: () => handleDeleteMember(row.value)
        }, {
          default: () => [
            h('n-icon', null, { default: () => h(Delete16Regular) })
          ]
        })
      ])
    }
  }
])

// 方法
const loadData = async () => {
  loading.value = true
  try {
    const result = await redisApi.getValue(props.connectionId, props.database, props.keyName)
    
    if (result) {
      try {
        const setData = JSON.parse(result) as string[]
        // 过滤掉空字符串和无效数据
        const validMembers = setData.filter(value => value !== null && value !== undefined && value.trim() !== '')
        members.value = validMembers.map(value => ({ value: value.toString() }))
        totalCount.value = members.value.length
      } catch (parseError) {
        console.error('Failed to parse Set data:', parseError)
        // 如果解析失败，尝试将结果作为单个成员处理
        members.value = [{ value: result }]
        totalCount.value = 1
      }
    } else {
      members.value = []
      totalCount.value = 0
    }
  } catch (error) {
    message.error(t('errors.loadError'))
    console.error('Failed to load Set data:', error)
    members.value = []
    totalCount.value = 0
  } finally {
    loading.value = false
  }
}

const handleAddMember = () => {
  addForm.value = ''
  showAddDialog.value = true
}

const handleConfirmAdd = async () => {
  if (!addFormRef.value) return
  
  try {
    await addFormRef.value.validate()
    adding.value = true
    
    await redisApi.sadd(props.connectionId, props.database, props.keyName, addForm.value)
    message.success(t('redis.set.addMemberSuccess'))
    showAddDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.set.addMemberFailed'))
    console.error('Failed to add member:', error)
  } finally {
    adding.value = false
  }
}

const handleEditMember = (member: SetMember) => {
  editForm.oldValue = member.value
  editForm.newValue = member.value
  showEditDialog.value = true
}

const handleConfirmEdit = async () => {
  if (!editFormRef.value) return
  
  try {
    await editFormRef.value.validate()
    editing.value = true
    
    // Set编辑需要先删除旧值，再添加新值
    await redisApi.srem(props.connectionId, props.database, props.keyName, editForm.oldValue)
    await redisApi.sadd(props.connectionId, props.database, props.keyName, editForm.newValue)
    
    message.success(t('redis.set.updateMemberSuccess'))
    showEditDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error(t('redis.set.updateMemberFailed'))
    console.error('Failed to update member:', error)
  } finally {
    editing.value = false
  }
}

const handleDeleteMember = (value: string) => {
  dialog.warning({
    title: t('common.confirmDelete'),
    content: t('redis.set.confirmDeleteMember', { value }),
    positiveText: t('common.delete'),
    negativeText: t('common.cancel'),
    onPositiveClick: async () => {
      try {
        await redisApi.srem(props.connectionId, props.database, props.keyName, value)
        message.success(t('redis.set.deleteMemberSuccess'))
        await loadData()
      } catch (error) {
        message.error(t('redis.set.deleteMemberFailed'))
        console.error('Failed to delete member:', error)
      }
    }
  })
}

// 生命周期
onMounted(() => {
  loadData()
})

// 监听键名变化
watch(() => props.keyName, () => {
  loadData()
})
</script>

<style scoped>
.set-viewer {
  display: flex;
  flex-direction: column;
  gap: 16px;
  height: 100%;
}

.set-header {
  padding: 16px;
  border-bottom: 1px solid var(--n-border-color);
}

.set-info {
  display: flex;
  align-items: center;
  gap: 8px;
}

.key-name {
  font-weight: 500;
  color: var(--n-text-color-1);
}

.set-content {
  flex: 1;
  padding: 0 16px 16px;
  overflow: hidden;
}

:deep(.n-data-table-th) {
  background-color: var(--n-table-header-color);
}

:deep(.n-data-table-td) {
  border-bottom: 1px solid var(--n-divider-color);
}

/* 按钮动画效果 */
:deep(.n-button) {
  transition: all 0.3s ease;
  min-width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
}

:deep(.n-button:hover) {
  transform: translateY(-2px) scale(1.1);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
}

/* 图标动画 */
:deep(.n-button .n-icon) {
  transition: all 0.3s ease;
  transform-origin: center;
}

:deep(.n-button:hover .n-icon) {
  transform: rotate(360deg) scale(1.2);
}
</style>