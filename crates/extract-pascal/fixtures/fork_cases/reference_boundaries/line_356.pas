unit Main;
interface
type
 TBase = class function Visible: Boolean; end;
 TSeries = class(TBase) Visible: Boolean; end;
 TConsumer = class
  Series: TSeries;
  function Evaluate: Boolean;
 end;
implementation
function TBase.Visible: Boolean; begin Result := True; end;
function TConsumer.Evaluate: Boolean; begin Result := Series.Visible; end;
end.