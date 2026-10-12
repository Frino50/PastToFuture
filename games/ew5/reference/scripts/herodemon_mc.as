package
{
   import Game.System.GameObject.Character.HeroDemon;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1617")]
   public dynamic class herodemon_mc extends HeroDemon
   {
      
      public function herodemon_mc()
      {
         super();
         addFrameScript(28,this.frame29,52,this.frame53,174,this.frame175,194,this.frame195,205,this.frame206,215,this.frame216,236,this.frame237,304,this.frame305);
      }
      
      internal function frame29() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame53() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame175() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame195() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame206() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame216() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame237() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame305() : *
      {
         stop();
      }
   }
}

