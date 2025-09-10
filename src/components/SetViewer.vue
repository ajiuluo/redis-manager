<template>
  <div class="set-viewer">
    <div class="set-header">
      <n-space justify="space-between" align="center">
        <div class="set-info">
          <n-tag type="info" size="small">Set</n-tag>
          <span class="key-name">{{ keyName }}</span>
          <n-tag size="small">{{ totalCount }} 个成员</n-tag>
        </div>
        <div class="set-actions">
          <n-button size="small" type="primary" @click="handleAddMember">
            <template #icon>
              <n-icon><Add16Regular /></n-icon>
            </template>
            添加成员
          </n-button>
          <n-button size="small" @click="refreshData">
            <template #icon>
              <n-icon><ArrowSync16Regular /></n-icon>
            </template>
            刷新
          </n-button>
        </div>
      </n-space>
    </div>

    <div class="set-content">
      <n-spin :show="loading">
        <n-empty v-if="!members.length && !loading" description="Set为空" />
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
    <n-modal v-model:show="showAddDialog" preset="dialog" title="添加Set成员">
      <template #default>
        <n-form
          ref="addFormRef"
          :model="addForm"
          :rules="addFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item label="成员值" path="value">
            <n-input
              v-model:value="addForm.value"
              type="textarea"
              :rows="3"
              placeholder="请输入成员值"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showAddDialog = false">取消</n-button>
          <n-button type="primary" @click="handleConfirmAdd" :loading="adding">
            确定
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 编辑成员对话框 -->
    <n-modal v-model:show="showEditDialog" preset="dialog" title="编辑成员">
      <template #default>
        <n-form
          ref="editFormRef"
          :model="editForm"
          :rules="editFormRules"
          label-placement="left"
          label-width="80px"
        >
          <n-form-item label="原值">
            <n-input :value="editForm.oldValue" readonly />
          </n-form-item>
          <n-form-item label="新值" path="newValue">
            <n-input
              v-model:value="editForm.newValue"
              type="textarea"
              :rows="3"
              placeholder="请输入新的成员值"
            />
          </n-form-item>
        </n-form>
      </template>
      <template #action>
        <n-space>
          <n-button @click="showEditDialog = false">取消</n-button>
          <n-button type="primary" @click="handleConfirmEdit" :loading="editing">
            确定
          </n-button>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted, watch, h } from 'vue'
import { useMessage, useDialog, type FormInst, type DataTableColumns } from 'naive-ui'
import {
  Add16Regular,
  ArrowSync16Regular,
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
const addFormRules = {
  value: {
    required: true,
    message: '请输入成员值',
    trigger: 'blur'
  }
}

const editFormRules = {
  newValue: {
    required: true,
    message: '请输入新的成员值',
    trigger: 'blur'
  }
}

// 表格列定义
const columns = computed<DataTableColumns<SetMember>>(() => [
  {
    title: '成员值',
    key: 'value',
    ellipsis: {
      tooltip: true
    }
  },
  {
    title: '操作',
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
        console.error('解析Set数据失败:', parseError)
        // 如果解析失败，尝试将结果作为单个成员处理
        members.value = [{ value: result }]
        totalCount.value = 1
      }
    } else {
      members.value = []
      totalCount.value = 0
    }
  } catch (error) {
    message.error('加载Set数据失败')
    console.error('加载Set数据失败:', error)
    members.value = []
    totalCount.value = 0
  } finally {
    loading.value = false
  }
}

const refreshData = () => {
  loadData()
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
    message.success('添加成员成功')
    showAddDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error('添加成员失败')
    console.error('添加成员失败:', error)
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
    
    message.success('更新成员成功')
    showEditDialog.value = false
    await loadData()
  } catch (error) {
    if (error && typeof error === 'object' && 'message' in error) {
      return
    }
    message.error('更新成员失败')
    console.error('更新成员失败:', error)
  } finally {
    editing.value = false
  }
}

const handleDeleteMember = (value: string) => {
  dialog.warning({
    title: '确认删除',
    content: `确定要删除成员 "${value}" 吗？`,
    positiveText: '删除',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        await redisApi.srem(props.connectionId, props.database, props.keyName, value)
        message.success('删除成员成功')
        await loadData()
      } catch (error) {
        message.error('删除成员失败')
        console.error('删除成员失败:', error)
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