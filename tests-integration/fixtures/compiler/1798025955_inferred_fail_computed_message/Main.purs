module Main where

import Prim.TypeError (class Fail, Doc, Text)

class Message :: Type -> Doc -> Constraint
class Message a message | a -> message

instance Message Int (Text "integers are forbidden")

explained :: forall a message. Message a message => Fail message => a -> Int
explained _ = 0

wrapper x = explained x

use :: Int
use = wrapper 1
