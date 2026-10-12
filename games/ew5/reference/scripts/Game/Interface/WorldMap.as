package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class WorldMap extends MovieClip
   {
      
      public var area3:MovieClip;
      
      public var btn_playmore:SimpleButton;
      
      public var area4:MovieClip;
      
      public var link_ew4:SimpleButton;
      
      public var btn_option:SimpleButton;
      
      public var link_ew2:SimpleButton;
      
      public var link_ew3:SimpleButton;
      
      public var link_ew1:SimpleButton;
      
      public var link_apple:SimpleButton;
      
      public var btn_credit:SimpleButton;
      
      public var link_kong:SimpleButton;
      
      public var btn_achievement:SimpleButton;
      
      public var btn_quit:SimpleButton;
      
      public var btn_save:SimpleButton;
      
      public var btn_formation:SimpleButton;
      
      public var area1:MovieClip;
      
      public var area2:MovieClip;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var confirmQuit:* = null;
      
      public function WorldMap()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         var _loc2_:* = undefined;
         var _loc3_:* = undefined;
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.confirmQuit = this.mGF.utilMgr.confirmDialogYesNo("Confirmation","Doing homework ?");
         this.link_ew1.addEventListener(MouseEvent.CLICK,this.linkEW1Click,false,0,true);
         this.link_ew2.addEventListener(MouseEvent.CLICK,this.linkEW2Click,false,0,true);
         this.link_ew3.addEventListener(MouseEvent.CLICK,this.linkEW3Click,false,0,true);
         this.link_ew4.addEventListener(MouseEvent.CLICK,this.linkEW4Click,false,0,true);
         this.link_apple.addEventListener(MouseEvent.CLICK,this.linkAppleClick,false,0,true);
         this.link_kong.addEventListener(MouseEvent.CLICK,this.linkKongClick,false,0,true);
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_formation.addEventListener(MouseEvent.CLICK,this.formationClick,false,0,true);
         this.btn_achievement.addEventListener(MouseEvent.CLICK,this.achievementClick,false,0,true);
         this.btn_credit.addEventListener(MouseEvent.CLICK,this.creditClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_option.addEventListener(MouseEvent.CLICK,this.optionClick,false,0,true);
         this.btn_quit.addEventListener(MouseEvent.CLICK,this.quitClick,false,0,true);
         this.btn_save.addEventListener(MouseEvent.CLICK,this.saveClick,false,0,true);
         this.area1.addEventListener(MouseEvent.CLICK,this.area1Click,false,0,true);
         this.area2.addEventListener(MouseEvent.CLICK,this.area2Click,false,0,true);
         this.area3.addEventListener(MouseEvent.CLICK,this.area3Click,false,0,true);
         this.area4.addEventListener(MouseEvent.CLICK,this.area4Click,false,0,true);
         this.area1.buttonMode = true;
         this.area2.buttonMode = true;
         this.area3.buttonMode = true;
         this.area4.buttonMode = true;
         this.area2.visible = false;
         this.area3.visible = false;
         this.area4.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",3) >= 1)
         {
            this.area2.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",6) >= 1)
         {
            this.area3.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",9) >= 1)
         {
            this.area4.visible = true;
         }
         this.mGF.achievementCheck();
         this.mGF.requestSave();
         if(this.mGF.datMgr.help_battle == 1 && this.mGF.datMgr.stageGetValue("normal",1) >= 1)
         {
            _loc2_ = new worldmap_first_popup_mc();
            _loc2_.init(this.mGF);
            this.mGF.datMgr.help_battle = 2;
         }
         else if(this.mGF.datMgr.help_battle == 2)
         {
            if(this.mGF.datMgr.stageGetValue("normal",12) == 1)
            {
               _loc3_ = new worldmap_ending_note_mc();
               _loc3_.init(this.mGF);
               this.mGF.datMgr.help_battle = 3;
            }
         }
      }
      
      public function destroy() : *
      {
         if(this.confirmQuit)
         {
            this.confirmQuit.destroy();
         }
         this.confirmQuit = null;
         this.area1.removeEventListener(MouseEvent.CLICK,this.area1Click);
         this.area2.removeEventListener(MouseEvent.CLICK,this.area2Click);
         this.area3.removeEventListener(MouseEvent.CLICK,this.area3Click);
         this.area4.removeEventListener(MouseEvent.CLICK,this.area4Click);
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.btn_formation.removeEventListener(MouseEvent.CLICK,this.formationClick);
         this.btn_achievement.removeEventListener(MouseEvent.CLICK,this.achievementClick);
         this.btn_credit.removeEventListener(MouseEvent.CLICK,this.creditClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_option.removeEventListener(MouseEvent.CLICK,this.optionClick);
         this.btn_quit.removeEventListener(MouseEvent.CLICK,this.quitClick);
         this.btn_save.removeEventListener(MouseEvent.CLICK,this.saveClick);
         this.link_ew1.removeEventListener(MouseEvent.CLICK,this.linkEW1Click);
         this.link_ew2.removeEventListener(MouseEvent.CLICK,this.linkEW2Click);
         this.link_ew3.removeEventListener(MouseEvent.CLICK,this.linkEW3Click);
         this.link_ew4.removeEventListener(MouseEvent.CLICK,this.linkEW4Click);
         this.link_apple.removeEventListener(MouseEvent.CLICK,this.linkAppleClick);
         this.link_kong.removeEventListener(MouseEvent.CLICK,this.linkKongClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy world ... ok !");
      }
      
      private function linkEW1Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW2Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-2/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW3Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-3/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkEW4Click(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.kongregate.com/games/rudy_sudarto/epic-war-4/?gamereferral=epic-war-5");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkAppleClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://itunes.apple.com/us/app/epic-war-3-war-of-heroes/id398316384?mt=8");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function linkKongClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.confirmQuit.isOk())
         {
            _loc2_ = new cover_mc();
            _loc2_.init(this.mGF);
            this.destroy();
         }
      }
      
      private function formationClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_mc();
         _loc2_.init(this.mGF);
      }
      
      private function saveClick(param1:MouseEvent) : void
      {
         this.mGF.datMgr.saveData();
         this.mGF.utilMgr.messagePop("saving completed ...");
      }
      
      private function achievementClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_achievement_mc();
         _loc2_.init(this.mGF);
      }
      
      private function helpClick(param1:MouseEvent) : void
      {
      }
      
      private function creditClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_credit_mc();
         _loc2_.init(this.mGF);
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function optionClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_option_mc();
         _loc2_.init(this.mGF);
      }
      
      private function quitClick(param1:MouseEvent) : void
      {
         var _loc2_:String = "Doing homework ?";
         var _loc3_:String = "Hitting the bunk already? Good night comrades!";
         var _loc4_:String = "Hey comrades, our fight is still not finished yet. Are you sure about that?";
         var _loc5_:String = "Our fights are almost done... should we really take a break?";
         var _loc6_:String = "Finished already? Don\'t forget about us, okay?";
         var _loc7_:Number = Math.random();
         if(_loc7_ >= 0 && _loc7_ < 0.2)
         {
            this.confirmQuit.setDesc(_loc2_);
         }
         else if(_loc7_ >= 0.2 && _loc7_ < 0.4)
         {
            this.confirmQuit.setDesc(_loc3_);
         }
         else if(_loc7_ >= 0.4 && _loc7_ < 0.6)
         {
            this.confirmQuit.setDesc(_loc4_);
         }
         else if(_loc7_ >= 0.6 && _loc7_ < 0.8)
         {
            this.confirmQuit.setDesc(_loc5_);
         }
         else
         {
            this.confirmQuit.setDesc(_loc6_);
         }
         this.confirmQuit.showDialog();
      }
      
      private function area1Click(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_area1_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function area2Click(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_area2_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function area3Click(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_area3_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function area4Click(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_area4_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
   }
}

