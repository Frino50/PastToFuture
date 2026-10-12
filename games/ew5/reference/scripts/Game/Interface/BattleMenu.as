package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   
   public class BattleMenu extends MovieClip
   {
      
      public var btn_resume:SimpleButton;
      
      public var speedBoost:MovieClip;
      
      public var btn_quit:SimpleButton;
      
      private var mGF:*;
      
      private var bSys:*;
      
      private var dispCont:*;
      
      public function BattleMenu()
      {
         super();
      }
      
      public function init(param1:*, param2:*) : *
      {
         this.mGF = param1;
         this.bSys = param2;
         this.dispCont = this.mGF.contMENU2;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_quit.addEventListener(MouseEvent.CLICK,this.quitClick,false,0,true);
         this.btn_resume.addEventListener(MouseEvent.CLICK,this.resumeClick,false,0,true);
         this.speedBoost.addEventListener(MouseEvent.CLICK,this.speedClick,false,0,true);
         this.speedBoost.gotoAndStop(1);
         if(this.mGF.stageRoot.stage.frameRate > 24)
         {
            this.speedBoost.gotoAndStop(2);
         }
         this.mGF.isPaused = true;
         trace("init battle menu ... ok !");
      }
      
      public function destroy() : *
      {
         this.btn_quit.removeEventListener(MouseEvent.CLICK,this.quitClick);
         this.btn_resume.removeEventListener(MouseEvent.CLICK,this.resumeClick);
         this.speedBoost.removeEventListener(MouseEvent.CLICK,this.speedClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.bSys = null;
         this.mGF = null;
         trace("destroy battle menu... ok !");
      }
      
      private function quitClick(param1:MouseEvent) : void
      {
         this.mGF.isPaused = false;
         if(this.bSys)
         {
            this.bSys.showBattleResult();
         }
         this.destroy();
      }
      
      private function resumeClick(param1:MouseEvent) : void
      {
         this.mGF.isPaused = false;
         this.destroy();
      }
      
      private function speedClick(param1:MouseEvent) : void
      {
         if(this.speedBoost.currentFrame == 1)
         {
            this.speedBoost.gotoAndStop(2);
            this.mGF.stageRoot.stage.frameRate = 24 * 4;
            this.mGF.stageRoot.stage.quality = "low";
         }
         else
         {
            this.speedBoost.gotoAndStop(1);
            this.mGF.stageRoot.stage.frameRate = 24;
            this.mGF.stageRoot.stage.quality = "high";
         }
      }
   }
}

