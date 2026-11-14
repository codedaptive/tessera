unit Meta;
interface
type
 TFoo = class
   class function Make(N: Integer): TFoo;
 end;
 TFooClass = class of TFoo;
 TOther = class
   class function Make(N: Integer): TOther;
 end;
procedure Run(Cls: TFooClass);
implementation
class function TFoo.Make(N: Integer): TFoo; begin Result := nil; end;
class function TOther.Make(N: Integer): TOther; begin Result := nil; end;
procedure Run(Cls: TFooClass);
begin
  Cls.Make(1);
end;
end.