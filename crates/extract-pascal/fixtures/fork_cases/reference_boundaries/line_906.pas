unit Tree;
interface
type
  PNode = ^TNode;
  TNode = record
    LastChild: PNode;
    procedure SetNextSibling(Value: PNode);
  end;
  TDecoy = class
    procedure SetNextSibling(Value: Pointer);
  end;
procedure Attach(Node, Child: PNode);
implementation
procedure TNode.SetNextSibling(Value: PNode); begin end;
procedure TDecoy.SetNextSibling(Value: Pointer); begin end;
procedure Attach(Node, Child: PNode);
begin
  Node.LastChild.SetNextSibling(Child);
end;
end.