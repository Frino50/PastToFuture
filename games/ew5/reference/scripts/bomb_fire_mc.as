package
{
   import Game.System.GameObject.Ammo.BombFire;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5635")]
   public dynamic class bomb_fire_mc extends BombFire
   {
      
      public function bomb_fire_mc()
      {
         super();
         addFrameScript(3,this.frame4,27,this.frame28);
      }
      
      internal function frame4() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame28() : *
      {
         stop();
      }
   }
}

