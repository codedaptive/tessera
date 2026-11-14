unit Main;

interface

uses Lib;

type
  TList2 = class
  private
    FOnChange: TNotifyEvent;
    FCount: Integer;
    FProc: procedure of object;
    FGetter: reference to function: Integer;
    FOnLoad,                 // a list's type comes at its end
    FOnSave: TNotifyEvent;
  public
    procedure Run;
    procedure Other;
    property OnChange: TNotifyEvent read FOnChange write FOnChange;
  end;

  TOtherList = class
  public
    procedure Fire;
  end;

var
  GLog: procedure(const Msg: string);
  GCount: Integer;

implementation

procedure TList2.Run;
begin
  FOnChange(Self);
  OnChange(Self);
  FProc();
  FGetter();
  GLog('x');
  FCount(1);
  GCount(1);
  FOnLoad(Self);
end;

procedure TList2.Other; begin end;

procedure TOtherList.Fire;
begin
  FOnChange(Self);
end;

end.
