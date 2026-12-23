module Main where

data Proxy a = Proxy

data Apply f a = Apply (f a)

data OfType (f :: Type -> Type) = OfType

type Pair a b = a -> b

data Parameter (a :: Missing) = Parameter InParameter

data InParameter = InParameter (Parameter WithParameter) (Proxy WithParameter)

data WithParameter a = WithParameter InParameter

data Signature :: Missing
data Signature = Signature (Apply Signature WithSignature) (Proxy WithSignature)

data WithSignature a = WithSignature Signature

data Annotation = Annotation (OfType (WithAnnotation :: Missing)) (Proxy WithAnnotation)

data WithAnnotation a = WithAnnotation Annotation

data Partial = Partial (OfType (WithPartial :: Pair Type)) (Proxy WithPartial)

data WithPartial a = WithPartial Partial

type MissingKind = Missing

data Synonym = Synonym (OfType (WithSynonym :: MissingKind)) (Proxy WithSynonym)

data WithSynonym a = WithSynonym Synonym
