import { createFileRoute, Link } from "@tanstack/react-router"
import { useTranslation } from "react-i18next"
import { ArrowLeft, ShieldAlert } from "lucide-react"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { EmptyState } from "@/components/empty-state"
import { useIsAdmin } from "@/components/auth-provider"
import { UsersTab } from "@/components/admin/users-tab"
import { DomainsTab } from "@/components/admin/domains-tab"
import { ModerationLogTab } from "@/components/admin/moderation-log-tab"
import { MaintenanceTab } from "@/components/admin/maintenance-tab"
import { useDocumentTitle } from "@/hooks/use-document-title"

export const Route = createFileRoute("/_app/admin")({
  component: AdminPage,
})

function AdminPage() {
  const { t } = useTranslation()
  useDocumentTitle(t("admin.title"))
  const isAdmin = useIsAdmin()

  return (
    <div className="space-y-4 p-4">
      <div className="flex items-center gap-3">
        <Link to="/settings" className="text-muted-foreground">
          <ArrowLeft className="size-5" />
        </Link>
        <h1 className="text-lg font-bold">{t("admin.title")}</h1>
      </div>

      {isAdmin ? (
        <Tabs defaultValue="users">
          <TabsList className="w-full">
            <TabsTrigger value="users">{t("admin.tabs.users")}</TabsTrigger>
            <TabsTrigger value="domains">{t("admin.tabs.domains")}</TabsTrigger>
            <TabsTrigger value="log">{t("admin.tabs.log")}</TabsTrigger>
            <TabsTrigger value="maintenance">{t("admin.tabs.maintenance")}</TabsTrigger>
          </TabsList>
          <TabsContent value="users"><UsersTab /></TabsContent>
          <TabsContent value="domains"><DomainsTab /></TabsContent>
          <TabsContent value="log"><ModerationLogTab /></TabsContent>
          <TabsContent value="maintenance"><MaintenanceTab /></TabsContent>
        </Tabs>
      ) : (
        <EmptyState icon={ShieldAlert} title={t("admin.adminsOnly")} />
      )}
    </div>
  )
}
