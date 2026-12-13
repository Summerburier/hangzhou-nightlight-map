import type { InjectionKey, Ref } from 'vue'

export interface ChoiceContext {
  name: string
  value: Readonly<Ref<string | number | undefined>>
  disabled: Readonly<Ref<boolean | undefined>>
  required: Readonly<Ref<boolean | undefined>>
  select: (value: string | number) => void
}

export interface TabsContext {
  variant: Readonly<Ref<'block' | 'capsule' | 'wedge'>>
  size: Readonly<Ref<'sm' | 'md'>>
}

export const radioGroupKey: InjectionKey<ChoiceContext> = Symbol('radio-group')
export const segmentGroupKey: InjectionKey<ChoiceContext> = Symbol('segment-group')
export const accordionGroupKey: InjectionKey<Readonly<Ref<string | undefined>>> = Symbol('accordion-group')
export const dialogCloseKey: InjectionKey<() => void> = Symbol('dialog-close')
export const tabsContextKey: InjectionKey<TabsContext> = Symbol('tabs-context')
