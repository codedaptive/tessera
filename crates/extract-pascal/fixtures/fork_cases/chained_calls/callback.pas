unit Unit1;

interface

type
  TJob = class
    procedure Start;
  end;

function Schedule(Proc: TProc): TJob;
procedure Worker;
procedure Run;

implementation

procedure TJob.Start; begin end;
function Schedule(Proc: TProc): TJob; begin Result := nil; end;
procedure Worker; begin end;

procedure Run;
begin
  Schedule(Worker).Start;
end;

end.
