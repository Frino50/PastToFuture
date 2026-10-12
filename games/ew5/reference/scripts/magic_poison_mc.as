package
{
   import Game.System.GameObject.Ammo.MagicPoison;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4531")]
   public dynamic class magic_poison_mc extends MagicPoison
   {
      
      public function magic_poison_mc()
      {
         super();
         addFrameScript(38,this.frame39);
      }
      
      internal function frame39() : *
      {
         stop();
      }
   }
}

