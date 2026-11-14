unit Decoys;

interface

function Ready: Boolean;
function Count: Integer;
function Items: Integer;
function Limit: Integer;
function Total: Integer;
function FItems: Integer;

implementation

function Ready: Boolean; begin Result := True; end;
function Count: Integer; begin Result := 0; end;
function Items: Integer; begin Result := 0; end;
function Limit: Integer; begin Result := 0; end;
function Total: Integer; begin Result := 0; end;
function FItems: Integer; begin Result := 0; end;

end.
