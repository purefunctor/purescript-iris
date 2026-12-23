module Iris.Effect where

data Services :: Type
data Services

data None :: Services
data None

data Environment :: Services -> Type
data Environment services

type role Environment nominal

class Has :: Type -> Services -> Constraint
class Has service services where
  getService :: Environment services -> service

class Fresh :: Type -> Services -> Constraint
class Fresh service services

class Subset :: Services -> Services -> Constraint
class Subset subset services

class Extend :: Services -> Services -> Services -> Constraint
class Extend services added extended | services added -> extended

class Singleton :: Type -> Services -> Constraint
class Singleton service services | service -> services

class ServiceKey :: Type -> Symbol -> Constraint
class ServiceKey service key | service -> key

data Bundle :: Type -> Type -> Type
data Bundle left right

infixr 4 type Bundle as &
