unit Main;
interface
type
 TLog = class
  procedure Add(const S: string); overload;
  procedure Add(I: Integer); overload;
 end;
implementation
procedure TLog.Add(const S: string); begin end;
procedure TLog.Add(I: Integer); begin end;
procedure Run(Log: TLog); begin Log.Add('x'); end;
end.