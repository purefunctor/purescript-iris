module Main where

foreign import data Custom :: Type

type Result = Constraint

class KindSynonym :: Type -> Result
class KindSynonym a

class ResultType :: Type -> Type
class ResultType a

class ResultCustom :: Custom
class ResultCustom

class ResultVariable :: forall k. k -> k
class ResultVariable a

class ResultForall :: Type -> forall k. Constraint
class ResultForall a

class ResultLateParameter :: Type -> forall k. k -> Constraint
class ResultLateParameter a
