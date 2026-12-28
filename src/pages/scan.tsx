import ScanContent from "@/contents/scan";
import { useScan } from "@/context/antivirus/scan";
import { ScanType } from "@/lib/types/enums";
import { GET_INITIAL_SCAN_STATE } from "@/lib/constants/states";
import { useEffect } from "react";
import { useParams, useSearchParams } from "react-router";

export default function ScanPage(){
     const [searchParams] = useSearchParams();
     const {type} = useParams<{type: ScanType}>();
     const {setScanState} = useScan();
     useEffect(() => {
          if (!type || !Object.values(ScanType).includes(type)) return;
          const paths = searchParams.getAll("path");
          const startedAt = Date.now();
          setScanState(prev => prev.status === "idle"
               ? {...GET_INITIAL_SCAN_STATE(type,paths), startedAt}
               : prev);
     }, [type,searchParams,setScanState]);
     return <ScanContent/>;
}
