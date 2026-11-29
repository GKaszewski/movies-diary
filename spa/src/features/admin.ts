import { z } from "zod"
import { keepPreviousData, useMutation, useQuery, useQueryClient } from "@tanstack/react-query"
import { paginatedSchema } from "@/lib/api/common"
import type { Paginated } from "@/lib/api/common"
import { del, get, post } from "@/lib/api/client"
import { diaryKeys } from "@/features/diary"
import { movieKeys } from "@/features/movies"

export const adminUserDtoSchema = z.object({
  id: z.string().uuid(),
  username: z.string(),
  email: z.string(),
  role: z.enum(["admin", "standard"]),
  joined_at: z.string(),
  review_count: z.number(),
})
export type AdminUserDto = z.infer<typeof adminUserDtoSchema>

export const adminUsersResponseSchema = paginatedSchema(adminUserDtoSchema)

export const moderationActionSchema = z.enum([
  "review_removed",
  "account_deleted",
  "domain_blocked",
  "domain_unblocked",
])
export type ModerationActionKind = z.infer<typeof moderationActionSchema>

export const moderationActionDtoSchema = z.object({
  id: z.string().uuid(),
  taken_at: z.string(),
  admin_id: z.string().uuid(),
  admin_username: z.string(),
  action: moderationActionSchema,
  target_username: z.string().optional(),
  target_movie_title: z.string().optional(),
  target_domain: z.string().optional(),
  reason: z.string().optional(),
})
export type ModerationActionDto = z.infer<typeof moderationActionDtoSchema>

export const moderationLogResponseSchema = paginatedSchema(moderationActionDtoSchema)

export const blockedDomainResponseSchema = z.object({
  domain: z.string(),
  reason: z.string().optional(),
  blocked_at: z.string(),
})
export type BlockedDomainResponse = z.infer<typeof blockedDomainResponseSchema>

export const addBlockedDomainRequestSchema = z.object({
  domain: z.string(),
  reason: z.string().optional(),
})
export type AddBlockedDomainRequest = z.infer<typeof addBlockedDomainRequestSchema>

export const ADMIN_PAGE_SIZE = 25

export type AdminPage = { offset: number }

function getAdminUsers(search: string, page: AdminPage) {
  return get<Paginated<AdminUserDto>>("/admin/users", {
    search: search || undefined,
    limit: ADMIN_PAGE_SIZE,
    offset: page.offset,
  })
}

function getModerationLog(page: AdminPage) {
  return get<Paginated<ModerationActionDto>>("/admin/moderation-log", {
    limit: ADMIN_PAGE_SIZE,
    offset: page.offset,
  })
}

function withReason(path: string, reason: string) {
  const trimmed = reason.trim()
  return trimmed ? `${path}?reason=${encodeURIComponent(trimmed)}` : path
}

export function reindexSearch() {
  return post("/admin/reindex-search")
}

function getBlockedDomains() {
  return get<BlockedDomainResponse[]>("/admin/blocked-domains")
}

function addBlockedDomain(data: AddBlockedDomainRequest) {
  return post("/admin/blocked-domains", data)
}

function removeBlockedDomain(domain: string, reason: string) {
  return del(withReason(`/admin/blocked-domains/${encodeURIComponent(domain)}`, reason))
}

/** An Admin's removal of someone else's Review; the reason goes to the Moderation Log. */
function removeReview(id: string, reason: string) {
  return del(withReason(`/reviews/${id}`, reason))
}

export const adminKeys = {
  all: ["admin"] as const,
  users: (search: string, page: AdminPage) => [...adminKeys.all, "users", search, page] as const,
  moderationLog: (page: AdminPage) => [...adminKeys.all, "moderation-log", page] as const,
  blockedDomains: () => [...adminKeys.all, "blocked-domains"] as const,
}

export function useAdminUsers(search: string, page: AdminPage) {
  return useQuery({
    queryKey: adminKeys.users(search, page),
    queryFn: () => getAdminUsers(search, page),
    placeholderData: keepPreviousData,
  })
}

export function useModerationLog(page: AdminPage) {
  return useQuery({
    queryKey: adminKeys.moderationLog(page),
    queryFn: () => getModerationLog(page),
    placeholderData: keepPreviousData,
  })
}

export function useRemoveReview() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ id, reason }: { id: string; reason: string }) => removeReview(id, reason),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: diaryKeys.all })
      qc.invalidateQueries({ queryKey: movieKeys.all })
      qc.invalidateQueries({ queryKey: ["activity-feed"] })
      qc.invalidateQueries({ queryKey: adminKeys.all })
    },
  })
}

export function useBlockedDomains() {
  return useQuery({
    queryKey: adminKeys.blockedDomains(),
    queryFn: getBlockedDomains,
  })
}

export function useAddBlockedDomain() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: (data: AddBlockedDomainRequest) => addBlockedDomain(data),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: adminKeys.all })
    },
  })
}

export function useRemoveBlockedDomain() {
  const qc = useQueryClient()
  return useMutation({
    mutationFn: ({ domain, reason }: { domain: string; reason: string }) =>
      removeBlockedDomain(domain, reason),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: adminKeys.all })
    },
  })
}
