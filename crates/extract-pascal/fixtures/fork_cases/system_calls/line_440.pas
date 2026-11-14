unit Main;

interface

uses SysUtils;

type
  THelperEvent =
    procedure(const Value: Variant) of object;
  TSetParams<T: class> = reference to procedure(const Obj: T);
  TFormatter = TFunc<Exception, string>;
  TCounter = Integer;
  TCount = TCounter;

  TWriter<T: class> = class
  private
    FOnHelp: THelperEvent;
    FSetParams: TSetParams<T>;
    FFormatter: TFormatter;
    FCount: TCount;
  public
    procedure Write(Obj: T; E: Exception);
  end;

implementation

procedure TWriter<T>.Write(Obj: T; E: Exception);
begin
  FOnHelp(1);
  FSetParams(Obj);
  FFormatter(E);
  FCount(1);
end;

end.
