unit Logs;
interface
type
  TSynLog = class
    class function Add: TSynLog;
    procedure Log(const Msg: string);
  end;
  TSynLogClass = class of TSynLog;
  ISynLogLike = interface
    procedure Log(const Msg: string);
  end;
  PBigInt = ^TBigInt;
  TBigInt = record
    function Copy: PBigInt;
    function MultiplyLow(Other: PBigInt): PBigInt;
  end;
  TDecoy = class
    function MultiplyLow(Other: Pointer): Pointer;
  end;
var
  DBLog: TSynLogClass;
procedure Run(a, b: PBigInt);
implementation
class function TSynLog.Add: TSynLog; begin Result := nil; end;
procedure TSynLog.Log(const Msg: string); begin end;
function TBigInt.Copy: PBigInt; begin Result := @Self; end;
function TBigInt.MultiplyLow(Other: PBigInt): PBigInt; begin Result := @Self; end;
function TDecoy.MultiplyLow(Other: Pointer): Pointer; begin Result := nil; end;
procedure Run(a, b: PBigInt);
begin
  DBLog.Add.Log('x');
  a^.Copy.MultiplyLow(b);
end;
end.