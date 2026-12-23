module Library where

data Proxy a = Proxy

type Const a b = a

data Parameter (a :: Const Type Proxy) = Parameter (Proxy a)

data Signature :: Const Type Proxy -> Type
data Signature a = Signature

type UsesParameter = Parameter Int

type UsesSignature = Signature Int
