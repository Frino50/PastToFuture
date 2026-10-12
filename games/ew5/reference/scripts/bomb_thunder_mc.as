package
{
   import Game.System.GameObject.Ammo.BombThunder;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol5660")]
   public dynamic class bomb_thunder_mc extends BombThunder
   {
      
      public function bomb_thunder_mc()
      {
         super();
         addFrameScript(1,this.frame2,14,this.frame15);
      }
      
      internal function frame2() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame15() : *
      {
         stop();
      }
   }
}

