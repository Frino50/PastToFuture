package
{
   import Game.System.GameObject.Ammo.MagicFire;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4482")]
   public dynamic class magic_fire_mc extends MagicFire
   {
      
      public function magic_fire_mc()
      {
         super();
         addFrameScript(25,this.frame26);
      }
      
      internal function frame26() : *
      {
         stop();
      }
   }
}

