import ScanContent from "@/contents/scan";
import { useScan } from "@/context/antivirus/scan";
import { AppLayout } from "@/components/layout";
import { lazy, Suspense } from "react";
import ScanMenuLoader from "@/loaders/scan/menu";
import useWindowTitle from "@/hooks/use-window-title";
import { useTranslation } from "react-i18next";
const ScanMenuContent = lazy(()=>import("@/contents/scan-menu"))

export default function ScanMenuPage(){
     const {scanState} = useScan();
     if (scanState.status !== "idle") return <ScanContent/>;
     return <IdleScanMenu/>;
}
function IdleScanMenu(){
     const {t} = useTranslation("scan")
     useWindowTitle(t("choose-scan-type"))
     return (
          <AppLayout className="space-y-4 gap-10 p-4">
               <Suspense fallback={<ScanMenuLoader/>}>
                    <ScanMenuContent/>
               </Suspense>
          </AppLayout>
     )
}