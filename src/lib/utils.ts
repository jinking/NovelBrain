// lib/utils - 通用工具函数

import { type ClassValue, clsx } from 'clsx';

/**
 * 合并 className 工具函数
 */
export function cn(...inputs: ClassValue[]) {
  return clsx(inputs);
}
