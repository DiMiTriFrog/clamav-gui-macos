import { getErrorMessage } from "@/lib/helpers";
import { ISchedulerData } from "@/lib/types/data";
import { invoke } from "@tauri-apps/api/core";
import { TFunction } from "i18next";
import { cache } from "react";
import { toast } from "sonner";

export const fetchSchedulerData = cache(async(errMsg: TFunction<"messages">,backendTxt: TFunction<"backend-errors">) => {
     try{
          const data = await invoke<ISchedulerData<"type">[]>("list_scheduler");
          const newData: ISchedulerData<"state">[] = data.map(({id,interval,scan_type,time,days,log_id, last_run})=>{
               const [hours, minutes] = time.split(":");
               const now = new Date();
               const nextScan = new Date(now);
               nextScan.setHours(Number(hours), Number(minutes), 0, 0);
               if (interval === "daily" && nextScan <= now) nextScan.setDate(nextScan.getDate()+1);
               if (interval === "weekly") {
                    const day = ["sun","mon","tue","wed","thu","fri","sat"].indexOf(days);
                    nextScan.setDate(nextScan.getDate()+(day-nextScan.getDay()+7)%7);
                    if(nextScan <= now) nextScan.setDate(nextScan.getDate()+7);
               }
               if (interval === "monthly") {
                    nextScan.setDate(1);
                    if(nextScan <= now) nextScan.setMonth(nextScan.getMonth()+1);
               }
               return ({
                    id,
                    interval,
                    scanType: scan_type,
                    lastScan: last_run ? new Date(last_run) : null,
                    nextScan,
                    log_id
               })
          })
          return newData
     } catch (err){
          toast.error(errMsg("fetch-error.scheduler"),{
               description: getErrorMessage(err,backendTxt)
          });
          return []
     }
})