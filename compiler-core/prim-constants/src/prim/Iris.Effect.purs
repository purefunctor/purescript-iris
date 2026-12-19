module Iris.Effect where

data Services :: Type
data Services

data None :: Services
data None

class Has :: Type -> Row Type -> Constraint
class Has service services where
  getService :: Record services -> service

class Extend :: Row Type -> Row Type -> Row Type -> Constraint
class Extend services added extended | services added -> extended

class ServiceKey :: Type -> Symbol -> Constraint
class ServiceKey service key | service -> key

data Bundle :: Type -> Type -> Type
data Bundle left right

infixr 4 type Bundle as &
