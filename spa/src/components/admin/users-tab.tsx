import { useState } from "react"
import { Link } from "@tanstack/react-router"
import { useTranslation } from "react-i18next"
import { toast } from "sonner"
import { Search, Trash2, Users } from "lucide-react"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"
import { Skeleton } from "@/components/ui/skeleton"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { EmptyState } from "@/components/empty-state"
import { DeleteAccountDialog } from "@/components/delete-account-dialog"
import { AdminPager } from "@/components/admin/admin-pager"
import { useAuth } from "@/components/auth-provider"
import { ADMIN_PAGE_SIZE, useAdminUsers } from "@/features/admin"
import type { AdminUserDto } from "@/features/admin"
import { useAdminDeleteUser } from "@/features/users"
import { useDebounce } from "@/hooks/use-debounce"
import { shortDate } from "@/lib/date"

export function UsersTab() {
  const { t } = useTranslation()
  const [search, setSearch] = useState("")
  const [offset, setOffset] = useState(0)
  const debouncedSearch = useDebounce(search.trim(), 300)
  const { data, isPending } = useAdminUsers(debouncedSearch, { offset })
  const [deleting, setDeleting] = useState<AdminUserDto | null>(null)

  return (
    <div className="space-y-3">
      <div className="relative">
        <Search className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          value={search}
          onChange={(e) => {
            setSearch(e.target.value)
            setOffset(0)
          }}
          placeholder={t("admin.users.searchPlaceholder")}
          className="pl-8"
        />
      </div>

      {isPending ? (
        <div className="space-y-2">
          {[1, 2, 3].map((i) => (
            <Skeleton key={i} className="h-12 rounded-xl" />
          ))}
        </div>
      ) : !data?.items.length ? (
        <EmptyState icon={Users} title={t("admin.users.none")} />
      ) : (
        <div className="rounded-xl bg-card">
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>{t("admin.users.account")}</TableHead>
                <TableHead className="hidden sm:table-cell">{t("admin.users.joined")}</TableHead>
                <TableHead className="text-right">{t("admin.users.reviews")}</TableHead>
                <TableHead className="w-10">
                  <span className="sr-only">{t("admin.users.actions")}</span>
                </TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {data.items.map((user) => (
                <UserRow key={user.id} user={user} onDelete={() => setDeleting(user)} />
              ))}
            </TableBody>
          </Table>
        </div>
      )}

      {data && (
        <AdminPager
          offset={offset}
          pageSize={ADMIN_PAGE_SIZE}
          totalCount={data.total_count}
          onOffsetChange={setOffset}
        />
      )}

      <DeleteUserDialog user={deleting} onClose={() => setDeleting(null)} />
    </div>
  )
}

function UserRow({ user, onDelete }: { user: AdminUserDto; onDelete: () => void }) {
  const { t } = useTranslation()
  const { auth } = useAuth()
  // Other admins are deletable server-side (except the last one); the UI leaves them out as a safety rail.
  const deletable = user.role !== "admin" && user.id !== auth?.user_id

  return (
    <TableRow>
      <TableCell className="max-w-0">
        <div className="flex items-center gap-1.5">
          <Link to="/users/$id" params={{ id: user.id }} className="truncate font-medium hover:underline">
            {user.username}
          </Link>
          {user.role === "admin" && <Badge variant="secondary">{t("admin.users.adminBadge")}</Badge>}
        </div>
        <p className="truncate text-xs text-muted-foreground">{user.email}</p>
      </TableCell>
      <TableCell className="hidden text-xs text-muted-foreground sm:table-cell">
        {user.joined_at ? shortDate(user.joined_at) : "—"}
      </TableCell>
      <TableCell className="text-right tabular-nums">{user.review_count}</TableCell>
      <TableCell>
        {deletable && (
          <Button
            variant="ghost"
            size="icon"
            className="size-8 text-red-400 hover:text-red-300"
            aria-label={t("deleteUser.action")}
            onClick={onDelete}
          >
            <Trash2 className="size-4" />
          </Button>
        )}
      </TableCell>
    </TableRow>
  )
}

function DeleteUserDialog({ user, onClose }: { user: AdminUserDto | null; onClose: () => void }) {
  const { t } = useTranslation()
  const adminDelete = useAdminDeleteUser()

  return (
    <DeleteAccountDialog
      open={!!user}
      onOpenChange={(open) => {
        if (!open) {
          adminDelete.reset()
          onClose()
        }
      }}
      title={t("deleteUser.title", { name: user?.username ?? "" })}
      description={t("deleteUser.warning")}
      passwordLabel={t("deleteUser.adminPassword")}
      confirmLabel={t("deleteUser.confirm")}
      pending={adminDelete.isPending}
      error={adminDelete.error}
      withReason
      onSubmit={(password, reason) => {
        if (!user) return
        adminDelete.mutate(
          { id: user.id, password, reason },
          {
            onSuccess: () => {
              toast.success(t("deleteUser.done"))
              onClose()
            },
          },
        )
      }}
    />
  )
}
