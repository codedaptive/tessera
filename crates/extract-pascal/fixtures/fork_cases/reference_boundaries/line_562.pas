unit Scope;
interface
uses Logger;
implementation
procedure RunLog; begin Logger.TLogger.Create.Write('x'); end;
procedure RunLog2; begin Logger.TLogger.Create().Write('x'); end;
end.