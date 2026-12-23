module Library where

class Lift :: (Type -> Constraint) -> Type -> Constraint
class constraint (Array a) <= Lift constraint a

type ApplyArray :: (Type -> Constraint) -> Type -> Constraint
type ApplyArray constraint a = constraint (Array a)

type ApplyClass
  :: ((Type -> Constraint) -> Type -> Constraint) -> (Type -> Constraint) -> Type -> Constraint
type ApplyClass class_ constraint = class_ constraint

infixr 0 type ApplyArray as $$
infixr 0 type ApplyClass as $@
