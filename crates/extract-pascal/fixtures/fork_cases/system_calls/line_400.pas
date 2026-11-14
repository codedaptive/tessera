unit Main;

interface

uses Classes, Lib;

type
  TFoo = class
  private
    FOnChange: TNotifyEvent;
  public
    procedure Fire(OnChange: TNotifyEvent);
    procedure Run(Data: Pointer);
    property OnChange: TNotifyEvent read FOnChange;
  end;

implementation

procedure TFoo.Fire(OnChange: TNotifyEvent);
begin
  OnChange(Self);
end;

procedure TFoo.Run(Data: Pointer);
var
  load: TLoad;
begin
  load := nil;
  load(Data);
end;

end.
