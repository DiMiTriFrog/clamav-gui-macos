import { lazy, Suspense, useEffect, useTransition } from "react";
import { DAYS_OF_THE_WEEK } from "@/lib/constants";
import { invoke } from "@tauri-apps/api/core";
import { toast } from "sonner";
import { useSettings } from "@/context/settings";
import { useTranslation } from "react-i18next";
import { getErrorMessage } from "@/lib/helpers";
import { useScheduler } from "@/context/antivirus/scheduler";
import { SchedulerType } from "@/lib/types/schemas";
import { SchedulerFormLoader, SchedulerTableHeaderLoader, SchedulerTableLoader } from "@/loaders/scheduler";

const SchedulerForm = lazy(()=>import("@/components/antivirus/scheduler-form"));
const SchedulerTable = lazy(()=>import("@/data-table/tables/scheduler"));
const SchedulerTableHeader = lazy(()=>import("./header"));

export default function SchedulerContent(){
     const {settings} = useSettings();
     const [isSubmitting, startSubmitTransition] = useTransition();
     const {schedulerState, refresh} = useScheduler()
     const {t: messageTxt} = useTranslation("messages");
     const {t: backendTxt} = useTranslation("backend-errors");
     const handleSchedule = (values: SchedulerType) => {
          if(!settings.enableSchedulerUI) return;
          startSubmitTransition(async()=>{
               try{
                    const currDay = (new Date().getDay()+6)%7;
                    await invoke("schedule_task",{
                         ...values,
                         days: values.days || DAYS_OF_THE_WEEK[currDay]
                    });
                    refresh();
               } catch (err) {
                    toast.error(messageTxt("schedule-scan-error"),{
                         description: getErrorMessage(err, backendTxt)
                    });
               }
          })
     }
     useEffect(()=>{
          if(!settings.enableSchedulerUI) return;
          refresh();
     },[refresh,settings.enableSchedulerUI])
     const {data} = schedulerState
     const {t} = useTranslation("scheduler")
     return !settings.enableSchedulerUI ? null : (
          <>
          <h1 className="text-2xl md:text-3xl lg:text-4xl font-medium border-b pb-2 w-fit">{t("title")}</h1>
          <p className="text-sm text-muted-foreground">macOS · Schedules use local time and require a signed-in session. Monthly jobs run on the first day of the month. Each job checks for signature updates and logs results without deleting files. Open the job menu to view its log.</p>
          <Suspense fallback={<SchedulerTableLoader/>}>
               <SchedulerTable
                    headerElement={(
                         <Suspense fallback={<SchedulerTableHeaderLoader/>}>
                              <SchedulerTableHeader isSubmitting={isSubmitting}/>
                         </Suspense>
                    )}
                    data={data}
               />
          </Suspense>
          <h2 className="text-xl md:text-2xl font-medium border-b pb-2 w-fit self-start text-left">{t("form.title")}</h2>
          <Suspense fallback={<SchedulerFormLoader/>}>
               <SchedulerForm
                    handleSubmit={handleSchedule}
                    isSubmitting={isSubmitting}
               />
          </Suspense>
          </>
     )
}
