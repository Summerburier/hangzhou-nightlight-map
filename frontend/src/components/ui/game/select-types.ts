export interface RoundedSelectOption<T extends string = string> {
  value: T
  label: string
  disabled?: boolean
  hidden?: boolean
  left?: string
  right?: string
  textValue?: string
}
